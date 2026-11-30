//! Route handlers.

use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};

use crate::models::{HealthResponse, SearchRequest, SearchResponse, SearchResult};

/// Shared application state (placeholder — wired to real clients in `main`).
#[derive(Clone)]
pub struct AppState {
    /// Qdrant collection name.
    pub collection: String,
}

/// `GET /api/v1/health`
pub async fn health() -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

/// `POST /api/v1/search`
///
/// In a full deployment this handler receives an `Arc<AppState>` with a live
/// `RetrievalEngine`. The stub returns a 503 with a helpful message so the
/// server can be exercised without a Qdrant instance.
pub async fn search(
    State(_state): State<AppState>,
    Json(req): Json<SearchRequest>,
) -> impl IntoResponse {
    // Guard: empty query
    if req.query.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "query must not be empty"})),
        )
            .into_response();
    }

    // Guard: empty tenant
    if req.tenant_id.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "tenant_id must not be empty"})),
        )
            .into_response();
    }

    // Stub response — real implementation calls sentinel-retrieval
    let results: Vec<SearchResult> = vec![SearchResult {
        id: "stub-id".to_string(),
        score: 0.0,
        text: "Connect a live Qdrant instance and wire RetrievalEngine to activate search."
            .to_string(),
        citation: None,
    }];

    let count = results.len();
    Json(SearchResponse {
        results,
        count,
        query: req.query,
    })
    .into_response()
}

/// `GET /metrics` — Prometheus text exposition stub.
pub async fn metrics() -> impl IntoResponse {
    // A real implementation would use `prometheus` or `metrics-exporter-prometheus`.
    let body = "# HELP sentinel_requests_total Total search requests\n\
                # TYPE sentinel_requests_total counter\n\
                sentinel_requests_total 0\n";
    (
        StatusCode::OK,
        [("content-type", "text/plain; version=0.0.4")],
        body,
    )
}
