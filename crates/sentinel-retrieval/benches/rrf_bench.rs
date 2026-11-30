use criterion::{criterion_group, criterion_main, Criterion};
use sentinel_retrieval::fusion::{ReciprocalRankFusion, SearchHit};

fn make_list(n: usize, offset: usize) -> Vec<SearchHit> {
    (0..n)
        .map(|i| SearchHit {
            id: format!("doc-{}", i + offset),
            score: 1.0,
            text: "text".to_string(),
            span_str: None,
        })
        .collect()
}

fn bench_rrf(c: &mut Criterion) {
    let rrf = ReciprocalRankFusion::default();
    let lists = vec![make_list(100, 0), make_list(100, 50)];
    c.bench_function("rrf_fuse_2x100", |b| b.iter(|| rrf.fuse(&lists)));
}

criterion_group!(benches, bench_rrf);
criterion_main!(benches);
