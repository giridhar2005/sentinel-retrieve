use qdrant_client::Qdrant;
use sentinel_core::{Document, TenantId};
use sentinel_index::{DenseEmbedder, PointIndexer, SchemaManager};
use sentinel_ingest::chunker::{Chunker, RecursiveChunker};
use sentinel_retrieval::{RetrievalEngine, SearchOptions};

#[tokio::test]
#[ignore = "requires running Qdrant on localhost:6334"]
async fn end_to_end_search() {
    let client = Qdrant::from_url("http://localhost:6334").build().unwrap();
    let collection = "sentinel_test";
    SchemaManager::new(&client, collection).ensure_collection().await.unwrap();
    let embedder = DenseEmbedder::try_new().unwrap();
    let tenant = TenantId::new("t").unwrap();
    let doc = Document::new(tenant.clone(), "d", "d://1", "Rust is fast. Qdrant stores vectors.");
    let chunks = RecursiveChunker::new(64, 8).unwrap().chunk(&doc).unwrap();
    PointIndexer::new(&client, collection, &embedder).index_chunks(&chunks).await.unwrap();
    let engine = RetrievalEngine::new(&client, collection, &embedder);
    let hits = engine.search(&tenant, "vectors", &SearchOptions::default()).await.unwrap();
    assert!(!hits.is_empty());
}
