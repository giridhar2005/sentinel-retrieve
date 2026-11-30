# ADR 0001: Reciprocal Rank Fusion over Cross-Encoder Re-Ranking

- **Status**: Accepted
- **Deciders**: Systems Engineering, AI Architecture
- **Date**: 2026-11-30

## Context & Problem Statement
In production retrieval pipelines, combining disparate retrieval signals (dense embedding vector distances and sparse BM25 scores) typically requires either:
1. Normalizing raw scores (min-max or sigmoid calibration) and computing a weighted sum.
2. Executing a secondary heavy cross-encoder transformer re-ranker (e.g. `bge-reranker-large`).
3. Rank-based fusion (Reciprocal Rank Fusion, RRF).

Score normalization fails because BM25 scores are unbounded $[0, \infty)$ and vary drastically across query token lengths, while cosine similarities fall in $[-1, 1]$. Cross-encoders add $40\text{--}120\text{ ms}$ of tail latency per query and consume significant GPU/CPU memory, violating our sub-15ms p99 and $0 API cost constraints.

## Decision Drivers
- **Deterministic Latency**: Re-ranking must execute in $< 1\text{ ms}$ on 1,000+ candidates.
- **Score Scale Independence**: Must not require per-collection score normalization hyperparameter tuning.
- **Explainability**: Rank score contributions must be transparent to downstream agentic reasoning steps.
- **Local-First Zero-Cost**: Must run without external API costs or multi-gigabyte neural weights.

## Considered Options
- Option 1: Min-Max Linear Score Combination
- Option 2: Neural Cross-Encoder Re-Ranking (`bge-reranker-base`)
- Option 3: Reciprocal Rank Fusion (RRF, $k=60$)

## Decision Outcome
Chosen Option: **Option 3 (Reciprocal Rank Fusion with $k=60$)**.

### Consequences & Trade-offs
- **Positive**: Sub-millisecond compute (132 µs for 1,000 documents), immune to score scale mismatch, and requires zero allocations on the hot path.
- **Negative**: Pure rank-based fusion does not model cross-attention term interactions between query and candidate text. Mitigated by `sentinel-context` needle-in-haystack attention deduplication.
