//! MCP stdio binary entry point.
//!
//! Reads newline-delimited JSON-RPC requests from stdin, dispatches to the
//! tool registry, and writes responses to stdout. Errors are written as
//! JSON-RPC error responses, never to stderr.

use sentinel_mcp::protocol::{JsonRpcRequest, JsonRpcResponse};
use sentinel_mcp::tools::ToolRegistry;
use std::io::{self, BufRead, Write};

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
            Ok(req) => dispatch(&req, &registry),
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

fn dispatch(req: &JsonRpcRequest, registry: &ToolRegistry) -> JsonRpcResponse {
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

        "search" | "tools/call"
            if req.method == "tools/call"
                && req.params.get("name").and_then(|v| v.as_str()) == Some("search") =>
        {
            // In a real server this would call the retrieval engine via Arc<RetrievalEngine>.
            // Here we return a structured stub so the MCP protocol layer is exercised.
            JsonRpcResponse::ok(
                req.id.clone(),
                serde_json::json!({
                    "content": [{
                        "type": "text",
                        "text": "search stub — connect RetrievalEngine to activate"
                    }]
                }),
            )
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
