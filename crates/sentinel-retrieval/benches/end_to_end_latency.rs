use criterion::{criterion_group, criterion_main, Criterion};
use sentinel_retrieval::fusion::{ReciprocalRankFusion, SearchHit};

fn bench_fusion_latency(c: &mut Criterion) {
    let rrf = ReciprocalRankFusion::default();
    let lists: Vec<Vec<SearchHit>> = (0..5)
        .map(|o| {
            (0..50)
                .map(|i| SearchHit {
                    id: format!("d-{}", i + o * 10),
                    score: 0.5,
                    text: "x".repeat(200),
                    span_str: None,
                })
                .collect()
        })
        .collect();
    c.bench_function("rrf_5x50", |b| b.iter(|| rrf.fuse(&lists)));
}

criterion_group!(benches, bench_fusion_latency);
criterion_main!(benches);
