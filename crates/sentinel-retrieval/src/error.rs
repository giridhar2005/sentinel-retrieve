//! Error types for retrieval and rank fusion.

use thiserror::Error;

/// Retrieval error conditions.
#[derive(Debug, Error)]
pub enum RetrievalError {
    /// Search execution failure against Qdrant.
    #[error("Search failed: {0}")]
    Search(String),

    /// Fusion or ranking computation error.
    #[error("Fusion error: {0}")]
    Fusion(String),

    /// Missing or invalid payload attributes.
    #[error("Malformed payload: {0}")]
    Payload(String),

    /// Index error propagation.
    #[error("Index error: {0}")]
    Index(#[from] sentinel_index::IndexError),

    /// Core domain error propagation.
    #[error("Core error: {0}")]
    Core(#[from] sentinel_core::CoreError),
}

/// Specialized Result for retrieval operations.
pub type RetrievalResult<T> = Result<T, RetrievalError>;
