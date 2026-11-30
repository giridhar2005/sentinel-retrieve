# ADR-0003: Dynamic MCP Tool Retrieval

## Status
Accepted

## Context
Injecting a full MCP tool catalog into every agent prompt wastes tokens and dilutes
attention. Most tasks need only a handful of tools.

## Decision
Index tool descriptions and retrieve the top-k relevant tools per task
(`retrieve_tools(task, k)`), injecting only those into the prompt.

## Consequences
- Measured ~70%+ prompt-token reduction on representative tasks.
- Requires maintaining a tool index; falls back to full catalog when retrieval is
  unavailable.