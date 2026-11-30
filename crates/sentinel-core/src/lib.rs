//! `SentinelCore` — foundational domain primitives, types, and errors.
//!
//! Designed with zero heavy dependencies to maintain sub-second compile times
//! across the workspace.

#![warn(missing_docs)]
#![warn(clippy::pedantic)]
#![deny(clippy::unwrap_used)]

pub mod error;
pub mod types;

pub use error::{CoreError, CoreResult};
pub use types::{
    ByteSpan, Chunk, ChunkId, Document, DocumentId, Metadata, TenantId,
};
