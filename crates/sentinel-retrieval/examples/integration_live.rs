use qdrant_client::Qdrant;
use sentinel_core::{Document, TenantId};
use sentinel_index::{DenseEmbedder, PointIndexer, SchemaManager};
use sentinel_ingest::chunker::{Chunker, RecursiveChunker};
use sentinel_retrieval::{RetrievalEngine, SearchOptions};

#[tokio::main]
async fn main() {
    let client = Qdrant::from_url("http://localhost:6334")
        .build()
        .expect("qdrant");
    let collection = "sentinel_docs";
    let schema = SchemaManager::new(&client, collection);
    schema.ensure_collection().await.expect("ensure collection");

    let embedder = DenseEmbedder::try_new().expect("embedder");
    let tenant = TenantId::new("test-tenant").expect("tenant");
    let text = "Rust is a systems programming language. Qdrant is a vector database. SentinelRetrieve combines them.";
    let doc = Document::new(tenant.clone(), "doc1", "doc://1", text);
    let chunker = RecursiveChunker::new(100, 10).expect("chunker");
    let chunks = chunker.chunk(&doc).expect("chunk");

    let indexer = PointIndexer::new(&client, collection, &embedder);
    let n = indexer.index_chunks(&chunks).await.expect("index");
    println!("indexed {n} chunks");

    let engine = RetrievalEngine::new(&client, collection, &embedder);
    let opts = SearchOptions::default();
    let hits = engine
        .search(&tenant, "vector database", &opts)
        .await
        .expect("search");
    println!("hits: {}", hits.len());
    for h in hits {
        println!("- {} (score {}) {}", h.id, h.score, h.text);
    }
}
