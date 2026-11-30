use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use sentinel_retrieval::fusion::{ReciprocalRankFusion, SearchHit};

/// Benchmark Reciprocal Rank Fusion at scale (10 to 5,000 scored documents)
fn bench_rrf(c: &mut Criterion) {
    let mut group = c.benchmark_group("rrf_scaling");
    let rrf = ReciprocalRankFusion::default();

    for size in [10, 100, 1000, 5000].iter() {
        let dense_hits: Vec<SearchHit> = (0..*size)
            .map(|i| SearchHit {
                id: format!("doc_{i}"),
                score: 1.0 / (i as f32 + 1.0),
                text: format!("Dense document text for index {i}"),
                span_str: None,
            })
            .collect();

        let sparse_hits: Vec<SearchHit> = (0..*size)
            .rev()
            .map(|i| SearchHit {
                id: format!("doc_{i}"),
                score: (i as f32) / (*size as f32),
                text: format!("Sparse document text for index {i}"),
                span_str: None,
            })
            .collect();

        group.bench_with_input(BenchmarkId::new("fusion_rrf", size), size, |b, _| {
            b.iter(|| {
                rrf.fuse(black_box(&[dense_hits.clone(), sparse_hits.clone()]))
            });
        });
    }

    group.finish();
}

criterion_group!(benches, bench_rrf);
criterion_main!(benches);
