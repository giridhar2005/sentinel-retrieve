//! Error types for `sentinel-guard`.

use thiserror::Error;

/// Guard layer errors.
#[derive(Debug, Error)]
pub enum GuardError {
    /// Query was blocked by injection detection.
    #[error("injection blocked: {reason}")]
    InjectionBlocked { reason: String },

    /// Query was blocked due to ACL violation.
    #[error("access denied: tenant {tenant} cannot access resource {resource}")]
    AccessDenied { tenant: String, resource: String },

    /// Audit signing failed.
    #[error("audit signing error: {0}")]
    AuditSigning(String),

    /// Regex compilation error (init-time only).
    #[error("regex compilation error: {0}")]
    Regex(String),
}

/// Convenience result alias.
pub type GuardResult<T> = Result<T, GuardError>;
