//! Request/response models for the REST API.

use serde::{Deserialize, Serialize};

/// Search request body.
#[derive(Debug, Deserialize)]
pub struct SearchRequest {
    /// Natural-language query string.
    pub query: String,
    /// Tenant namespace to search within.
    pub tenant_id: String,
    /// Maximum results to return (default 5).
    #[serde(default = "default_k")]
    pub k: u64,
}

const fn default_k() -> u64 {
    5
}

/// A single search result.
#[derive(Debug, Serialize)]
pub struct SearchResult {
    /// Chunk or point ID.
    pub id: String,
    /// Relevance score (higher is better).
    pub score: f32,
    /// Matched text excerpt.
    pub text: String,
    /// Source citation (file + line range, if available).
    pub citation: Option<String>,
}

/// Search response body.
#[derive(Debug, Serialize)]
pub struct SearchResponse {
    /// Ordered list of matching chunks.
    pub results: Vec<SearchResult>,
    /// Total results returned.
    pub count: usize,
    /// Query echo for debugging.
    pub query: String,
}

/// Health check response.
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    /// Service status.
    pub status: &'static str,
    /// Service version from `CARGO_PKG_VERSION`.
    pub version: &'static str,
}
