//! Error types for the ingestion pipeline.

use thiserror::Error;

/// Ingestion-specific error conditions.
#[derive(Debug, Error)]
pub enum IngestError {
    /// Document content or chunk failed validation.
    #[error("Validation failed: {0}")]
    Validation(String),

    /// Parsing failure for structured content (Markdown, CSV, etc.).
    #[error("Parse error in {format}: {reason}")]
    Parse {
        /// Content format (e.g. "markdown", "csv").
        format: &'static str,
        /// Description of the parsing failure.
        reason: String,
    },

    /// Chunker configuration error.
    #[error("Invalid chunker configuration: {0}")]
    InvalidConfiguration(String),

    /// Pipeline channel capacity or processing error.
    #[error("Pipeline error: {0}")]
    Pipeline(String),

    /// IO failure during file reading.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Core domain error propagation.
    #[error("Core error: {0}")]
    Core(#[from] sentinel_core::CoreError),
}

/// Specialized Result for ingestion operations.
pub type IngestResult<T> = Result<T, IngestError>;
