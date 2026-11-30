//! Error types for index and vector operations.

use thiserror::Error;

/// Indexing and vector error conditions.
#[derive(Debug, Error)]
pub enum IndexError {
    /// Qdrant client or RPC error.
    #[error("Qdrant error: {0}")]
    Qdrant(String),

    /// Embedding computation error.
    #[error("Embedding failure: {0}")]
    Embedding(String),

    /// Schema or collection configuration error.
    #[error("Schema error: {0}")]
    Schema(String),

    /// Point or payload conversion error.
    #[error("Payload conversion error: {0}")]
    Conversion(String),

    /// Core domain error propagation.
    #[error("Core error: {0}")]
    Core(#[from] sentinel_core::CoreError),
}

/// Specialized Result for indexing operations.
pub type IndexResult<T> = Result<T, IndexError>;
