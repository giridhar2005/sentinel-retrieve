//! High-throughput concurrent ingestion pipeline with backpressure.

use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use tracing::info;

use crate::chunker::Chunker;
use crate::dedup::ContentDeduplicator;
use crate::error::{IngestError, IngestResult};
use sentinel_core::{Chunk, Document};

/// Metrics collected during an ingestion pipeline run.
#[derive(Debug, Default, Clone, Copy)]
pub struct IngestionStats {
    /// Total documents processed.
    pub documents_processed: usize,
    /// Total chunks generated.
    pub chunks_created: usize,
    /// Total duplicate chunks dropped.
    pub duplicates_dropped: usize,
    /// Total raw bytes ingested.
    pub total_bytes_ingested: usize,
}

/// Pipeline configuration parameters.
#[derive(Debug, Clone)]
pub struct PipelineConfig {
    /// Buffer size for the bounded `mpsc` channel (backpressure threshold).
    pub channel_capacity: usize,
    /// Number of concurrent chunking worker tasks.
    pub worker_count: usize,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self {
            channel_capacity: 64,
            worker_count: 4,
        }
    }
}

/// Concurrency pipeline ingesting documents through chunking and deduplication.
pub struct IngestionPipeline {
    config: PipelineConfig,
    chunker: Arc<dyn Chunker>,
}

impl IngestionPipeline {
    /// Constructs a new [`IngestionPipeline`] with the given chunker and config.
    #[must_use]
    pub fn new(chunker: Arc<dyn Chunker>, config: PipelineConfig) -> Self {
        Self { config, chunker }
    }

    /// Ingests a batch of [`Document`] instances concurrently with backpressure.
    ///
    /// # Errors
    /// Returns [`IngestError`] if pipeline workers fail.
    pub async fn process_batch(
        &self,
        documents: Vec<Document>,
    ) -> IngestResult<(Vec<Chunk>, IngestionStats)> {
        let (tx, rx) = mpsc::channel::<Document>(self.config.channel_capacity);
        let (chunk_tx, mut chunk_rx) = mpsc::channel::<Vec<Chunk>>(self.config.channel_capacity);

        let mut stats = IngestionStats {
            documents_processed: documents.len(),
            ..Default::default()
        };

        for doc in &documents {
            stats.total_bytes_ingested += doc.content.len();
        }

        // Spawn producer task
        tokio::spawn(async move {
            for doc in documents {
                if tx.send(doc).await.is_err() {
                    break;
                }
            }
        });

        // Spawn worker pool
        let mut workers = JoinSet::new();
        let chunker = Arc::clone(&self.chunker);
        let shared_rx = Arc::new(tokio::sync::Mutex::new(rx));

        for _ in 0..self.config.worker_count {
            let rx = Arc::clone(&shared_rx);
            let chunker = Arc::clone(&chunker);
            let chunk_tx = chunk_tx.clone();

            workers.spawn(async move {
                loop {
                    let doc = {
                        let mut lock = rx.lock().await;
                        lock.recv().await
                    };

                    match doc {
                        Some(d) => match chunker.chunk(&d) {
                            Ok(chunks) => {
                                if chunk_tx.send(chunks).await.is_err() {
                                    break;
                                }
                            }
                            Err(e) => {
                                tracing::error!("Chunking failed: {e}");
                            }
                        },
                        None => break,
                    }
                }
            });
        }
        drop(chunk_tx); // Drop initial sender so rx closes when workers complete

        // Collect and deduplicate
        let mut deduplicator = ContentDeduplicator::new();
        let mut final_chunks = Vec::new();

        while let Some(batch) = chunk_rx.recv().await {
            let (unique, dups) = deduplicator.filter_unique(batch);
            stats.duplicates_dropped += dups;
            final_chunks.extend(unique);
        }

        while let Some(res) = workers.join_next().await {
            res.map_err(|e| IngestError::Pipeline(e.to_string()))?;
        }

        stats.chunks_created = final_chunks.len();
        info!(
            docs = stats.documents_processed,
            chunks = stats.chunks_created,
            dups = stats.duplicates_dropped,
            bytes = stats.total_bytes_ingested,
            "Ingestion pipeline batch completed"
        );

        Ok((final_chunks, stats))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunker::FixedSizeChunker;
    use sentinel_core::TenantId;

    #[tokio::test]
    async fn test_pipeline_concurrent_batch() {
        let tenant = TenantId::new("pipeline-test").unwrap();
        let chunker = Arc::new(FixedSizeChunker::new(50, 10).unwrap());
        let pipeline = IngestionPipeline::new(chunker, PipelineConfig::default());

        let mut docs = Vec::new();
        for i in 0..10 {
            docs.push(Document::new(
                tenant.clone(),
                format!("doc_{i}.txt"),
                format!("file:///doc_{i}.txt"),
                format!("This is the content of document number {i} with some extra padding text."),
            ));
        }

        let (chunks, stats) = pipeline.process_batch(docs).await.unwrap();
        assert_eq!(stats.documents_processed, 10);
        assert!(!chunks.is_empty());
        assert_eq!(stats.chunks_created, chunks.len());
    }
}
