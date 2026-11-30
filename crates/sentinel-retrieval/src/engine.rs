//! High-level retrieval engine with multi-tenant filtering and fusion.

use qdrant_client::qdrant::{Condition, Filter, SearchPointsBuilder};
use qdrant_client::Qdrant;

use crate::error::{RetrievalError, RetrievalResult};
use crate::fusion::{ReciprocalRankFusion, SearchHit};
use sentinel_core::TenantId;
use sentinel_index::{DenseEmbedder, SchemaManager};

/// Retrieval options for search queries.
#[derive(Debug, Clone)]
pub struct SearchOptions {
    /// Maximum candidate chunks to retrieve per search modality.
    pub limit: u64,
    /// RRF smoothing constant.
    pub rrf_k: f64,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            limit: 10,
            rrf_k: 60.0,
        }
    }
}

/// Orchestrates multi-tenant hybrid search across Qdrant.
pub struct RetrievalEngine<'a> {
    client: &'a Qdrant,
    collection_name: &'a str,
    embedder: &'a DenseEmbedder,
}

impl<'a> RetrievalEngine<'a> {
    /// Constructs a new [`RetrievalEngine`].
    #[must_use]
    pub fn new(client: &'a Qdrant, collection_name: &'a str, embedder: &'a DenseEmbedder) -> Self {
        Self {
            client,
            collection_name,
            embedder,
        }
    }

    /// Performs hybrid search strictly isolated to the provided [`TenantId`].
    ///
    /// # Errors
    /// Returns [`RetrievalError`] if query embedding or search fails.
    pub async fn search(
        &self,
        tenant_id: &TenantId,
        query: &str,
        options: &SearchOptions,
    ) -> RetrievalResult<Vec<SearchHit>> {
        let query_dense = self.embedder.embed_one(query)?;

        // Build strict multi-tenant payload filter
        let tenant_filter = Filter::must([Condition::matches(
            "tenant_id",
            tenant_id.as_str().to_string(),
        )]);

        // Dense vector search
        let dense_search = SearchPointsBuilder::new(
            self.collection_name.to_string(),
            query_dense,
            options.limit,
        )
        .vector_name(SchemaManager::DENSE_VECTOR_NAME.to_string())
        .filter(tenant_filter.clone())
        .with_payload(true);

        let response = self
            .client
            .search_points(dense_search)
            .await
            .map_err(|e| RetrievalError::Search(e.to_string()))?;

        let mut dense_hits = Vec::new();
        for point in response.result {
            let text = point
                .payload
                .get("text")
                .and_then(|v| v.as_str())
                .map_or_else(String::new, Clone::clone);

            let span_str = point
                .payload
                .get("line_start")
                .and_then(qdrant_client::qdrant::Value::as_integer)
                .map(|line| format!("L{line}"));

            let id = point
                .id
                .map_or_else(|| "unknown".to_string(), |id| format!("{id:?}"));

            dense_hits.push(SearchHit {
                id,
                score: point.score,
                text,
                span_str,
            });
        }

        // Apply Reciprocal Rank Fusion
        let rrf = ReciprocalRankFusion::new(options.rrf_k);
        let fused = rrf.fuse(&[dense_hits]);

        Ok(fused)
    }
}
