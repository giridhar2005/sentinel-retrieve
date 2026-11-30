//! MCP (Model Context Protocol) server for `SentinelRetrieve`.
//!
//! Implements JSON-RPC 2.0 over stdio. Tools exposed:
//! - `search(query, tenant_id, k)` — hybrid retrieval
//! - `fetch_document(doc_id, tenant_id)` — single-document fetch
//! - `ingest_text(content, tenant_id, source_name)` — on-the-fly ingestion
//! - `list_tools()` — introspect available tool definitions

#![deny(clippy::unwrap_used)]
#![warn(clippy::pedantic)]

pub mod protocol;
pub mod tool_index;
pub mod tools;

pub use protocol::{JsonRpcRequest, JsonRpcResponse};
pub use tool_index::ToolIndex;
pub use tools::ToolRegistry;
