//! Core error definitions across the `SentinelRetrieve` platform.

use thiserror::Error;

/// Core domain errors in `SentinelRetrieve`.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoreError {
    /// Provided tenant ID violates naming or format constraints.
    #[error("Invalid tenant ID: {0}")]
    InvalidTenantId(String),

    /// Byte span bounds are invalid (start > end or outside document range).
    #[error("Invalid byte span: start {start} exceeds end {end}")]
    InvalidSpan {
        /// Byte offset start.
        start: usize,
        /// Byte offset end.
        end: usize,
    },

    /// Document content or chunk payload failed validation.
    #[error("Validation failed: {0}")]
    Validation(String),

    /// Serialization or deserialization failure.
    #[error("Serialization error: {0}")]
    Serialization(String),
}

/// Generic platform Result type.
pub type CoreResult<T> = Result<T, CoreError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_core_error_display() {
        let err = CoreError::InvalidTenantId("".to_string());
        assert_eq!(err.to_string(), "Invalid tenant ID: ");

        let span_err = CoreError::InvalidSpan { start: 10, end: 5 };
        assert_eq!(
            span_err.to_string(),
            "Invalid byte span: start 10 exceeds end 5"
        );
    }
}
