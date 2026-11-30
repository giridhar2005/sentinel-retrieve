//! Batched point insertion into Qdrant with payload serialization.

use std::collections::HashMap;

use qdrant_client::qdrant::{PointStruct, UpsertPointsBuilder, Value};
use qdrant_client::Qdrant;

use crate::embed::DenseEmbedder;
use crate::error::{IndexError, IndexResult};
use crate::schema::SchemaManager;
use sentinel_core::Chunk;

/// Ingestion indexer pushing chunks to Qdrant.
pub struct PointIndexer<'a> {
    client: &'a Qdrant,
    collection_name: &'a str,
    embedder: &'a DenseEmbedder,
}

impl<'a> PointIndexer<'a> {
    /// Constructs a new [`PointIndexer`].
    #[must_use]
    pub fn new(client: &'a Qdrant, collection_name: &'a str, embedder: &'a DenseEmbedder) -> Self {
        Self {
            client,
            collection_name,
            embedder,
        }
    }

    /// Indexes a batch of [`Chunk`] records into Qdrant.
    ///
    /// # Errors
    /// Returns [`IndexError`] if embedding or upsert fails.
    pub async fn index_chunks(&self, chunks: &[Chunk]) -> IndexResult<usize> {
        if chunks.is_empty() {
            return Ok(0);
        }

        let texts: Vec<&str> = chunks.iter().map(|c| c.text.as_str()).collect();
        let dense_vectors = self.embedder.embed_batch(&texts)?;

        let mut points = Vec::with_capacity(chunks.len());

        for (chunk, dense_vec) in chunks.iter().zip(dense_vectors) {
            let mut payload: HashMap<String, Value> = HashMap::new();
            payload.insert(
                "tenant_id".to_string(),
                Value::from(chunk.tenant_id.as_str()),
            );
            payload.insert(
                "document_id".to_string(),
                Value::from(chunk.document_id.to_string()),
            );
            payload.insert(
                "chunk_index".to_string(),
                Value::from(i64::try_from(chunk.chunk_index).unwrap_or(0)),
            );
            payload.insert("text".to_string(), Value::from(chunk.text.as_str()));
            payload.insert(
                "token_count".to_string(),
                Value::from(i64::try_from(chunk.token_count).unwrap_or(0)),
            );
            payload.insert(
                "byte_start".to_string(),
                Value::from(i64::try_from(chunk.byte_span.start).unwrap_or(0)),
            );
            payload.insert(
                "byte_end".to_string(),
                Value::from(i64::try_from(chunk.byte_span.end).unwrap_or(0)),
            );
            payload.insert(
                "line_start".to_string(),
                Value::from(i64::try_from(chunk.byte_span.line_start).unwrap_or(0)),
            );
            payload.insert(
                "line_end".to_string(),
                Value::from(i64::try_from(chunk.byte_span.line_end).unwrap_or(0)),
            );

            let mut vectors_map = HashMap::new();
            vectors_map.insert(
                SchemaManager::DENSE_VECTOR_NAME.to_string(),
                dense_vec,
            );

            points.push(PointStruct::new(
                chunk.id.to_string(),
                vectors_map,
                payload,
            ));
        }

        let builder = UpsertPointsBuilder::new(self.collection_name.to_string(), points);
        self.client
            .upsert_points(builder)
            .await
            .map_err(|e| IndexError::Qdrant(e.to_string()))?;

        Ok(chunks.len())
    }
}
