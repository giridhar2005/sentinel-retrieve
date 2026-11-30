# ADR-0001: Hybrid Search with Reciprocal Rank Fusion

## Status
Accepted

## Context
Single-modality retrieval (dense-only or sparse-only) underperforms on heterogeneous
queries: dense embeddings excel at semantic paraphrase but miss exact lexical matches
(e.g. error codes, identifiers), while sparse BM25 excels at exact terms but misses
paraphrases.

## Decision
Run dense (HNSW) and sparse (BM25) searches in parallel and fuse results with
Reciprocal Rank Fusion:

`RRF(d) = sum_{m in M} 1 / (k + r_m(d))`, with `k = 60`.

## Consequences
- No score normalization required across modalities.
- Deterministic, parameter-light fusion.
- Adds one extra search round-trip per query (acceptable; searches are concurrent).
- Tuning `k` is the only fusion knob; default 60 matches literature.