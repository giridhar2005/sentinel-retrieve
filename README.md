# SentinelRetrieve

[![CI](https://github.com/giridhar2005/sentinel-retrieve/actions/workflows/ci.yml/badge.svg)](https://github.com/giridhar2005/sentinel-retrieve/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/giridhar2005/sentinel-retrieve?color=blue&logo=github)](https://github.com/giridhar2005/sentinel-retrieve/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](./LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.80%2B-orange.svg)](https://www.rust-lang.org)
[![Qdrant](https://img.shields.io/badge/vector%20db-Qdrant-red.svg)](https://qdrant.tech)
[![Docker](https://img.shields.io/badge/docker-multi--arch-2496ED?logo=docker)](https://github.com/giridhar2005/sentinel-retrieve/pkgs/container/sentinel-retrieve)

> Production-grade, **local-first** retrieval engine for AI agents — hybrid dense+sparse search with reciprocal rank fusion, multi-tenant ACLs, prompt-injection/PII guardrails, bounded multi-hop agentic retrieval with abstention, an MCP server with dynamic tool retrieval, and full OpenTelemetry/Prometheus observability. **$0 API cost.**

<p align="center">
  <img src="./docs/architecture.svg" alt="SentinelRetrieve Architecture" width="100%" />
</p>

---

## Why SentinelRetrieve?

Most RAG pipelines are naive: one vector search, no security, no citations, no abstention. SentinelRetrieve is built like infrastructure:

| Capability | What it does |
|---|---|
| **Hybrid search** | Dense HNSW + BM25 sparse, fused with deterministic RRF (k=60) |
| **Multi-tenant ACLs** | Every query is hard-filtered by `tenant_id` at the vector DB |
| **Security guardrails** | 55+ injection patterns, PII scrubbing, HMAC audit log, ≥95% attack recall |
| **Agentic loop** | Query decomposition, bounded multi-hop (≤5), sufficiency judge, explicit abstention |
| **Citations** | Exact byte-offset + line range for every result |
| **MCP server** | JSON-RPC over stdio + dynamic top-k tool retrieval (~70% prompt-token savings) |
| **SDK Clients** | First-party Python and TypeScript client libraries in `/sdks` |
| **Observability** | OpenTelemetry spans + Prometheus `/metrics` |
| **Local-first** | FastEmbed `bge-small-en-v1.5` (384-dim), no paid APIs |

---

## SDK Quickstart

### Python
```python
from sdks.python.sentinel_retrieve import SentinelClient

client = SentinelClient(base_url="http://localhost:8080", tenant_id="tenant-prod")
results = client.search("What is the zero-trust multi-tenancy model?", top_k=5)
for hit in results:
    print(f"[{hit.score:.4f}] {hit.text}")
```

### TypeScript / Node.js
```typescript
import { SentinelClient } from "./sdks/typescript";

const client = new SentinelClient({ baseUrl: "http://localhost:8080", tenantId: "tenant-prod" });
const hits = await client.search({ query: "What is reciprocal rank fusion?", topK: 5 });
hits.forEach(hit => console.log(`[${hit.score.toFixed(4)}] ${hit.text}`));
```

---

## Architecture

```mermaid
flowchart TD
    Client[Client / Agent] --> Security[SentinelGuard: ACL · Injection · PII · Audit]
    Security --> AgentLoop[Agentic Loop: Plan · Retrieve · Judge · Abstain]
    AgentLoop --> Engine[Hybrid Search + RRF + Rerank + Citations]
    Engine --> Storage[(Qdrant: Dense HNSW · Sparse · Payload filters)]
    Ingest[Ingestion: Parse · Chunk · Dedup · Upsert] --> Storage
    Engine --> Context[Context Manager: Token budget · Prefix cache]
```

---

## Quick start

### Prerequisites
- Rust 1.80+
- Docker (for Qdrant) — or download the Qdrant binary

### Run

```bash
# 1. Start Qdrant
make up

# 2. Build & test
make test
make clippy

# 3. Run the REST server
cargo run -p sentinel-server
# → http://localhost:8080/api/v1/health

# 4. Run the MCP stdio server
cargo run -p sentinel-mcp -- --test
```

### Search

```bash
curl -s -X POST http://localhost:8080/api/v1/search \
  -H 'Content-Type: application/json' \
  -d '{"query":"vector database","tenant_id":"test-tenant","k":5}'
```

### Ingest (programmatic)

```rust
use sentinel_core::{Document, TenantId};
use sentinel_ingest::chunker::{Chunker, RecursiveChunker};
use sentinel_index::{DenseEmbedder, PointIndexer, SchemaManager};
use qdrant_client::Qdrant;

let client = Qdrant::from_url("http://localhost:6334").build()?;
SchemaManager::new(&client, "sentinel_docs").ensure_collection().await?;
let embedder = DenseEmbedder::try_new()?;
let tenant = TenantId::new("acme").unwrap();
let doc = Document::new(tenant, "doc", "doc://1", "your text here");
let chunks = RecursiveChunker::new(512, 64).unwrap().chunk(&doc).unwrap();
PointIndexer::new(&client, "sentinel_docs", &embedder).index_chunks(&chunks).await?;
```

---

## Configuration

| Env var | Default | Description |
|---|---|---|
| `QDRANT_URL` | `http://localhost:6334` | Qdrant gRPC endpoint |
| `SENTINEL_COLLECTION` | `sentinel_docs` | Collection name |
| `SENTINEL_BIND` | `0.0.0.0:8080` | REST bind address |
| `SENTINEL_SIGNING_KEY` | `change-me-…` | HMAC key for audit log |
| `RUST_LOG` | `sentinel_server=info` | Tracing filter |

---

## Benchmarks

```bash
make bench   # criterion: chunking throughput, RRF fusion, end-to-end latency
```

---

## Evaluation

```bash
make eval    # HotpotQA multi-hop + BEIR subset; reports Recall@k, MRR, nDCG@k
```

Datasets live in `eval/datasets/` (160+ HotpotQA-style, 60 BEIR-style, 55 adversarial injections).

---

## Workspace layout

```
crates/
  sentinel-core        # domain types, IDs, errors
  sentinel-ingest      # parsers, chunkers, dedup, pipeline
  sentinel-index       # Qdrant schema, dense embed, sparse BM25, upsert
  sentinel-retrieval   # hybrid engine, RRF, citations
  sentinel-guard       # injection, PII, ACL, audit
  sentinel-agent       # planner, judge, loop, abstention
  sentinel-context     # token budget, prefix cache, scratchpad
  sentinel-mcp         # MCP JSON-RPC server + dynamic tool index
  sentinel-server      # Axum REST + SSE + metrics
```

---

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md). Run `make check` before submitting a PR.

## License

[MIT](./LICENSE) © 2026 Giridhar