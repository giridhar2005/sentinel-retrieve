//! `SentinelIndex` — Qdrant dual dense + sparse vector indexing and schema management.

#![warn(missing_docs)]
#![warn(clippy::pedantic)]
#![deny(clippy::unwrap_used)]

pub mod embed;
pub mod error;
pub mod schema;
pub mod simd;
pub mod sparse;
pub mod upsert;

pub use embed::DenseEmbedder;
pub use error::{IndexError, IndexResult};
pub use schema::SchemaManager;
pub use simd::{cosine_similarity, dot_product};
pub use sparse::{SparseTokenizer, SparseVector};
pub use upsert::PointIndexer;
