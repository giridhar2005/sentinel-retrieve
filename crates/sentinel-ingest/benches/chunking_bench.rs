use criterion::{criterion_group, criterion_main, Criterion};
use sentinel_core::{Document, TenantId};
use sentinel_ingest::chunker::{Chunker, RecursiveChunker};

fn bench_chunking(c: &mut Criterion) {
    let text = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. ".repeat(10_000);
    let tenant = TenantId::new("bench").expect("tenant");
    let doc = Document::new(tenant, "bench", "bench://doc", text);
    let chunker = RecursiveChunker::new(512, 64).expect("chunker");
    c.bench_function("recursive_chunk_512", |b| b.iter(|| chunker.chunk(&doc)));
}

criterion_group!(benches, bench_chunking);
criterion_main!(benches);
