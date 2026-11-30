# ADR-0004: Local Inference with FastEmbed (Zero API Cost)

## Status
Accepted

## Context
The project targets $0 API cost and local-first development.

## Decision
Use FastEmbed-rs with `bge-small-en-v1.5` for dense embeddings and a local
cross-encoder reranker. No paid embedding APIs.

## Consequences
- ~130MB model download on first run.
- Embedding throughput limited by local CPU/GPU; acceptable for dev and eval.