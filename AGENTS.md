# AGENTS.md — Guidance for AI Coding Agents

> This file is the entry point for any AI agent (Claude, Gemini, GPT-4, etc.)
> working in this repository. Read it completely before making any changes.

## Repository Overview

**SentinelRetrieve** is a production-grade Rust retrieval engine for AI agents with:
- Qdrant vector database (local via Docker)
- FastEmbed-rs `bge-small-en-v1.5` dense embeddings (no paid APIs)
- BM25-style sparse indexing (xxhash token hashing)
- Reciprocal Rank Fusion (RRF) hybrid search
- Multi-hop agentic retrieval loop with abstention
- MCP (Model Context Protocol) JSON-RPC server
- Axum REST API
- Full security layer (injection detection, PII scrubbing, ACL, HMAC audit)

## Quick Start

```bash
# Start Qdrant
make up

# Run unit tests (no Qdrant required)
make test

# Run full integration tests
make test-integration

# Clippy (all warnings as errors)
make clippy

# Format
make fmt

# Run evaluation harness
make eval
```

## Workspace Layout

```
sentinel-retrieve/
├── Cargo.toml              ← workspace root
├── Makefile
├── docker-compose.yml
├── Dockerfile
├── .env.example
├── AGENTS.md               ← you are here
├── docs/
│   └── adr/               ← Architecture Decision Records
├── eval/                  ← Python evaluation harness
│   ├── harness/
│   │   ├── runner.py      ← Recall@k, MRR, nDCG@10, latency
│   │   ├── metrics.py     ← faithfulness, citation accuracy, abstention rate
│   │   └── ablation.py    ← 6-variant ablation table
│   └── datasets/
│       ├── hotpotqa_sample.json  ← 100 multi-hop HotpotQA questions
│       └── adversarial_injections.json  ← 50+ injection payloads
└── crates/
    ├── sentinel-core       ← domain types: TenantId, Document, Chunk
    ├── sentinel-ingest     ← parsers, chunkers, dedup, pipeline
    ├── sentinel-index      ← Qdrant schema, dense embed, sparse BM25, upsert
    ├── sentinel-retrieval  ← search engine, RRF fusion, citations
    ├── sentinel-guard      ← injection detection, PII, ACL, audit log
    ├── sentinel-agent      ← agentic loop, query planner, sufficiency judge
    ├── sentinel-context    ← token budgeting, prefix cache, scratchpad
    ├── sentinel-mcp        ← MCP JSON-RPC stdio server
    └── sentinel-server     ← Axum REST API
```

## Engineering Standards

### Must Never Break
- `#![deny(clippy::unwrap_used)]` in every crate's `lib.rs`
- `cargo clippy --workspace -- -D warnings` must pass with zero warnings
- All public types must have doc comments
- No cross-tenant data access (enforced by `TenantGuard`)

### Coding Conventions
- Use `thiserror` for all error types — no `anyhow` in library crates
- Use `tracing::{info, warn, error, debug}` — never `println!` or `eprintln!` in lib code
- All `usize as f64` casts must be annotated with `#[allow(clippy::cast_precision_loss)]`
- All `usize as i64` casts must use `i64::try_from(...).unwrap_or(0)`
- Use `#[must_use]` on all pure functions returning values

### Testing
- Unit tests: `#[cfg(test)] mod tests` in the same file
- Integration tests (Qdrant required): in `tests/` subdirectory
- Use `testcontainers` for integration tests when possible
- Minimum coverage: each module must have at least one test

### Git Commits
Every commit must end with:
```
Co-authored-by: OpenBot <335604065+openbotgit[bot]@users.noreply.github.com>
```

## Qdrant API Notes (v1.20.x)

- `VectorsConfigBuilder::add_named_vector_params(name, params)` — not `.config()`
- `BinaryQuantizationBuilder::default().always_ram(true)` — works
- `CreateFieldIndexCollectionBuilder::new(col, field, FieldType)` — has `::new()`
- `SearchPointsBuilder::new(collection, vector, limit)` — standard
- `SparseVectorParams` goes in named vectors as `"sparse"` name

## FastEmbed Notes (v4.9.x)

```rust
let opts = InitOptions::new(EmbeddingModel::BGESmallENV15);
let model = TextEmbedding::try_new(opts)?;
let embeddings = model.embed(texts, None)?; // Vec<Vec<f32>>
```

## Security Architecture

Injection detection covers 12 block patterns and 5 suspicious patterns.
Every search request goes through:
1. `InjectionDetector::analyse()` — block or flag
2. `PiiScrubber::scrub()` on results
3. `TenantGuard::check_access()` on every result chunk
4. `AuditLogger::log()` for all security events

## Extending the System

### Add a new parser
1. Implement `Parser` trait in `sentinel-ingest/src/parser.rs`
2. Add a variant to the `ParsedDoc` enum if needed
3. Register in `IngestionPipeline::new()`

### Add a new retrieval modality
1. Add a search method to `RetrievalEngine`
2. Add the result list to the `fuse()` call in `engine.rs`
3. No other changes needed — RRF handles the rest

### Add a new MCP tool
1. Add a `ToolDefinition` in `sentinel-mcp/src/tools.rs`
2. Add a match arm in `dispatch()` in `main.rs`
3. Add a handler function in `handlers.rs`

## Known Limitations

- Sparse search requires Qdrant sparse vector support (v1.7+)
- FastEmbed downloads model weights on first run (~130MB for BGE-small)
- The eval harness requires a running server (`make up && cargo run -p sentinel-server`)
- MCP `tools/call` for `search` returns a stub without a live Qdrant instance
