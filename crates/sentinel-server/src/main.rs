//! `sentinel-server` binary entry point.

use sentinel_server::{build_router, handlers::AppState};
use std::net::SocketAddr;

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

    let state = AppState { collection };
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
