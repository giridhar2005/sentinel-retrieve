//! MCP stdio binary entry point.

use qdrant_client::Qdrant;
use sentinel_core::TenantId;
use sentinel_index::{DenseEmbedder, SchemaManager};
use sentinel_mcp::protocol::{JsonRpcRequest, JsonRpcResponse};
use sentinel_mcp::tools::ToolRegistry;
use sentinel_retrieval::{RetrievalEngine, SearchOptions};
use std::io::{self, BufRead, Write};
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--test") {
        let registry = ToolRegistry::new();
        println!("MCP self-test: {} tools registered", registry.list().len());
        for t in registry.list() {
            println!("  - {}", t.name);
        }
        return;
    }

    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            std::env::var("RUST_LOG")
                .unwrap_or_else(|_| "sentinel_mcp=info".to_string())
                .as_str(),
        )
        .init();

    let registry = ToolRegistry::new();

    // Optional live Qdrant wiring
    let collection =
        std::env::var("SENTINEL_COLLECTION").unwrap_or_else(|_| "sentinel_docs".to_string());
    let qdrant_url =
        std::env::var("QDRANT_URL").unwrap_or_else(|_| "http://localhost:6334".to_string());

    let (client, embedder) = match (
        Qdrant::from_url(&qdrant_url).build(),
        DenseEmbedder::try_new(),
    ) {
        (Ok(c), Ok(e)) => {
            let client = Arc::new(c);
            let embedder = Arc::new(e);
            let schema = SchemaManager::new(&client, &collection);
            let _ = schema.ensure_collection().await;
            (Some(client), Some(embedder))
        }
        _ => {
            tracing::warn!("Qdrant/embedder unavailable; MCP search will return stubs");
            (None, None)
        }
    };

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut stdout = stdout.lock();

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) if l.trim().is_empty() => continue,
            Ok(l) => l,
            Err(e) => {
                tracing::error!("stdin read error: {e}");
                break;
            }
        };

        let response = match serde_json::from_str::<JsonRpcRequest>(&line) {
            Err(e) => {
                JsonRpcResponse::err(serde_json::Value::Null, -32700, format!("parse error: {e}"))
            }
            Ok(req) => {
                dispatch(
                    &req,
                    &registry,
                    client.clone(),
                    embedder.clone(),
                    &collection,
                )
                .await
            }
        };

        let mut response_json = serde_json::to_string(&response).unwrap_or_else(|_| {
            r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32603,"message":"internal"}}"#
                .to_string()
        });
        response_json.push('\n');

        if stdout.write_all(response_json.as_bytes()).is_err() {
            break;
        }
        let _ = stdout.flush();
    }
}

async fn dispatch(
    req: &JsonRpcRequest,
    registry: &ToolRegistry,
    client: Option<Arc<Qdrant>>,
    embedder: Option<Arc<DenseEmbedder>>,
    collection: &str,
) -> JsonRpcResponse {
    match req.method.as_str() {
        "list_tools" | "tools/list" => {
            let tools: Vec<_> = registry
                .list()
                .iter()
                .map(|t| {
                    serde_json::json!({
                        "name": t.name,
                        "description": t.description,
                        "inputSchema": t.parameters,
                    })
                })
                .collect();
            JsonRpcResponse::ok(req.id.clone(), serde_json::json!({ "tools": tools }))
        }

        "search" => handle_search(req, client, embedder, collection).await,

        "tools/call" => {
            let name = req
                .params
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if name == "search" {
                handle_search(req, client, embedder, collection).await
            } else {
                JsonRpcResponse::err(req.id.clone(), -32601, format!("tool not found: {name}"))
            }
        }

        _ if registry.find(&req.method).is_some() => JsonRpcResponse::ok(
            req.id.clone(),
            serde_json::json!({
                "content": [{
                    "type": "text",
                    "text": format!("tool '{}' registered but requires a live Qdrant instance", req.method)
                }]
            }),
        ),

        _ => JsonRpcResponse::err(
            req.id.clone(),
            -32601,
            format!("method not found: {}", req.method),
        ),
    }
}

async fn handle_search(
    req: &JsonRpcRequest,
    client: Option<Arc<Qdrant>>,
    embedder: Option<Arc<DenseEmbedder>>,
    collection: &str,
) -> JsonRpcResponse {
    // Extract args from either top-level or params.arguments
    let args = req
        .params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| req.params.clone());

    let query = args
        .get("query")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let tenant_id = args
        .get("tenant_id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let k = args.get("k").and_then(|v| v.as_u64()).unwrap_or(5).max(1);

    if query.trim().is_empty() || tenant_id.trim().is_empty() {
        return JsonRpcResponse::err(req.id.clone(), -32602, "missing query or tenant_id");
    }

    if let (Some(client), Some(embedder)) = (client, embedder) {
        let tenant = match TenantId::new(&tenant_id) {
            Ok(t) => t,
            Err(e) => return JsonRpcResponse::err(req.id.clone(), -32602, format!("{e}")),
        };
        let engine = RetrievalEngine::new(&client, collection, &embedder);
        let opts = SearchOptions {
            limit: k,
            ..Default::default()
        };
        match engine.search(&tenant, &query, &opts).await {
            Ok(hits) => {
                let text = hits
                    .iter()
                    .map(|h| format!("[{}] {}", h.id, h.text))
                    .collect::<Vec<_>>()
                    .join("\n");
                JsonRpcResponse::ok(
                    req.id.clone(),
                    serde_json::json!({
                        "content": [{ "type": "text", "text": text }]
                    }),
                )
            }
            Err(e) => JsonRpcResponse::err(req.id.clone(), -32603, format!("{e}")),
        }
    } else {
        JsonRpcResponse::ok(
            req.id.clone(),
            serde_json::json!({
                "content": [{ "type": "text", "text": "search stub — connect Qdrant to activate" }]
            }),
        )
    }
}
