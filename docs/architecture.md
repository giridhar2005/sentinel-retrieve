# Architecture

See README and the ADRs in `docs/adr/`. High-level flow: Client -> Security
(SentinelGuard) -> Agentic Loop -> Retrieval Engine (hybrid RRF) -> Qdrant
storage. Ingestion pipeline runs in parallel with backpressure.