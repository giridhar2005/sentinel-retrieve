//! `sentinel-server` binary entry point.

use qdrant_client::Qdrant;
use sentinel_index::{DenseEmbedder, SchemaManager};
use sentinel_server::{build_router, handlers::AppState};
use std::net::SocketAddr;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG")
                .unwrap_or_else(|_| "sentinel_server=info,tower_http=debug".to_string())
                .as_str(),
        )
        .init();

    let collection =
        std::env::var("SENTINEL_COLLECTION").unwrap_or_else(|_| "sentinel_docs".to_string());

    let qdrant_url =
        std::env::var("QDRANT_URL").unwrap_or_else(|_| "http://localhost:6333".to_string());

    let client = match Qdrant::from_url(&qdrant_url).build() {
        Ok(c) => Arc::new(c),
        Err(e) => {
            tracing::error!("failed to connect to Qdrant: {e}");
            std::process::exit(1);
        }
    };

    let embedder = match DenseEmbedder::try_new() {
        Ok(e) => Arc::new(e),
        Err(e) => {
            tracing::error!("failed to load embedder: {e}");
            std::process::exit(1);
        }
    };

    // Ensure collection exists
    let schema = SchemaManager::new(&client, &collection);
    if let Err(e) = schema.ensure_collection().await {
        tracing::warn!("ensure_collection failed (Qdrant may be unavailable): {e}");
    }

    let state = AppState {
        client,
        embedder,
        collection,
    };
    let app = build_router(state);

    let addr: SocketAddr = std::env::var("SENTINEL_BIND")
        .unwrap_or_else(|_| "0.0.0.0:8080".to_string())
        .parse()
        .unwrap_or_else(|_| SocketAddr::from(([0, 0, 0, 0], 8080)));

    tracing::info!("listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind failed");
    axum::serve(listener, app).await.expect("server error");
}
