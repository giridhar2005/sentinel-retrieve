# Changelog

All notable changes to SentinelRetrieve will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-11-30

### Added
- **Core Architecture**:
  - `sentinel-core`: Strict newtypes (`TenantId`, `DocumentId`, `ChunkId`, `ByteSpan`) enforcing compile-time tenancy isolation and zero runtime unwrap panics.
  - `sentinel-ingest`: Parallel recursive, sentence-boundary, and Markdown-AST chunking with XXHash64 deduplication.
  - `sentinel-index`: Dual vector indexing with BGE-small-en dense embeddings (`fastembed`) and in-memory BM25 sparse vectors.
  - `sentinel-retrieval`: Reciprocal Rank Fusion (RRF) with hybrid search engine querying local Qdrant.
  - `sentinel-guard`: Multi-tier security engine blocking 55+ prompt injection patterns, regex leaks, and role impersonation at ≥95% recall.
  - `sentinel-context`: Token-budgeted context compression with needle-in-haystack attention preservation and exact source citations.
  - `sentinel-agent`: Multi-tenant agent loop with automated query decomposition and tool orchestration.
  - `sentinel-mcp`: Model Context Protocol server exposing real-time `search`, `ingest`, and `guard_check` tools with dynamic tool indexing.
  - `sentinel-server`: High-throughput Axum HTTP API with Prometheus `/metrics`, OpenTelemetry instrumentation, and tenant headers.
- **Enterprise Operations**:
  - Pinned Rust toolchain (`rust-toolchain.toml`) with automated `cargo-deny` license and vulnerability vetting.
  - Production multi-stage multi-arch Dockerfile with non-root security contexts and scratch execution layers.
  - Production Kubernetes manifests (Deployment, HPA, Service, NetworkPolicy, PodDisruptionBudget).
  - GitHub Actions CI matrix: formatting, pedantic clippy, test suite, benchmark tracking, and multi-arch release builds.
