//! Route handlers.

use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use qdrant_client::Qdrant;
use sentinel_core::TenantId;
use sentinel_index::DenseEmbedder;
use sentinel_retrieval::{RetrievalEngine, SearchOptions};
use std::sync::Arc;

use crate::models::{HealthResponse, SearchRequest, SearchResponse, SearchResult};

/// Shared application state.
#[derive(Clone)]
pub struct AppState {
    /// Qdrant client.
    pub client: Arc<Qdrant>,
    /// Dense embedder.
    pub embedder: Arc<DenseEmbedder>,
    /// Qdrant collection name.
    pub collection: String,
}

/// `GET /` - Web UI Console
pub async fn ui() -> impl IntoResponse {
    axum::response::Html(include_str!("../static/index.html"))
}

/// `GET /api/v1/health`
pub async fn health() -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

/// `POST /api/v1/search`
pub async fn search(
    State(state): State<AppState>,
    Json(req): Json<SearchRequest>,
) -> impl IntoResponse {
    if req.query.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "query must not be empty"})),
        )
            .into_response();
    }
    if req.tenant_id.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "tenant_id must not be empty"})),
        )
            .into_response();
    }

    let tenant = match TenantId::new(&req.tenant_id) {
        Ok(t) => t,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": format!("{e}")})),
            )
                .into_response();
        }
    };

    let engine = RetrievalEngine::new(&state.client, &state.collection, &state.embedder);
    let opts = SearchOptions {
        limit: req.k.max(1),
        ..Default::default()
    };

    match engine.search(&tenant, &req.query, &opts).await {
        Ok(hits) => {
            let results: Vec<SearchResult> = hits
                .into_iter()
                .map(|h| SearchResult {
                    id: h.id,
                    score: h.score,
                    text: h.text,
                    citation: h.span_str,
                })
                .collect();
            let count = results.len();
            Json(SearchResponse {
                results,
                count,
                query: req.query,
            })
            .into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("{e}")})),
        )
            .into_response(),
    }
}

/// `GET /metrics`
pub async fn metrics() -> impl IntoResponse {
    let body = "# HELP sentinel_requests_total Total search requests\n\
                # TYPE sentinel_requests_total counter\n\
                sentinel_requests_total 0\n";
    (
        StatusCode::OK,
        [("content-type", "text/plain; version=0.0.4")],
        body,
    )
}
