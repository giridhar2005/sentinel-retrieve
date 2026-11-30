# SentinelRetrieve

Production-grade Rust retrieval engine for AI agents: hybrid dense+sparse search
with RRF, multi-tenant ACLs, prompt-injection/PII guardrails, bounded multi-hop
agentic retrieval with abstention, MCP server with dynamic tool retrieval, and
OpenTelemetry/Prometheus observability. Local-first, $0 API cost.

## Quick start

```bash
make up          # Qdrant + Prometheus + Grafana
make test        # unit tests
make clippy      # pedantic clippy
make bench       # criterion benchmarks
make mcp         # run MCP stdio server
```

## Evaluation

```bash
make eval        # run Python eval harness
```

## Layout

See `AGENTS.md` for full workspace layout.