//! Axum router assembly.

use axum::{
    routing::{get, post},
    Router,
};

use crate::handlers::{health, metrics, search, AppState};

/// Builds the full application router.
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/v1/health", get(health))
        .route("/api/v1/search", post(search))
        .route("/metrics", get(metrics))
        .with_state(state)
}
