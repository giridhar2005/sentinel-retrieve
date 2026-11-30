# ADR 0002: Hard Vector Payload Tenancy Isolation vs Logical Namespace Sharding

- **Status**: Accepted
- **Deciders**: Security Architecture, AI Infrastructure
- **Date**: 2026-11-30

## Context & Problem Statement
Multi-tenant AI agent deployments are vulnerable to catastrophic cross-tenant data leaks. We evaluated whether to support tenancy via:
1. Separate Qdrant vector collections per tenant.
2. Single unified collection with hard-filtered `must` payload clauses matching validated `TenantId` newtypes.

Separate collections incur high OS file descriptor overhead, prolonged cluster startup times, and idle RAM consumption when scaling to thousands of tenants.

## Decision Outcome
Chosen Option: **Single Unified Qdrant Collection with Compile-Time Validated `TenantId` Filters**.

### Invariants Enforced
1. **Compile-time Guarantee**: The core Rust API prohibits stringly-typed tenant parameters. Only a validated `TenantId` newtype can be passed to search methods.
2. **Database Hard-Filter**: Every generated Qdrant filter encapsulates:
   ```json
   { "must": [{ "key": "tenant_id", "match": { "value": "<tenant>" } }] }
   ```
3. **Audit Ledger**: Attempted access across tenant boundaries triggers an immediate security alert in `sentinel-guard` with an SHA-256 HMAC cryptographic signature.
