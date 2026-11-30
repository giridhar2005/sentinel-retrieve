# ADR-0002: Bounded Agentic Retrieval Loop and Abstention

## Status
Accepted

## Context
Multi-hop questions need iterative retrieval, but unbounded loops risk runaway cost
and hallucination. The system must also refuse to answer when evidence is insufficient.

## Decision
Implement a state machine with a hard `MAX_HOPS` (default 5). Each hop decomposes
the query, retrieves evidence, and judges sufficiency. When evidence is insufficient
or relevance is below threshold, abstain explicitly instead of guessing.

## Consequences
- Predictable worst-case latency and token cost.
- Explicit abstention improves trust and evaluation (abstention accuracy metric).
- May under-answer complex queries that need more than 5 hops; tunable.