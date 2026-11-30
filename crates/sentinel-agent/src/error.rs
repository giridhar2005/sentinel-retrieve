//! Error types for `sentinel-agent`.

use thiserror::Error;

/// Agent loop errors.
#[derive(Debug, Error)]
pub enum AgentError {
    /// The retrieval engine returned an error.
    #[error("retrieval error: {0}")]
    Retrieval(String),

    /// The agent exceeded its maximum hop count without sufficient evidence.
    #[error("max hops ({max}) exceeded without sufficient evidence for query: {query}")]
    MaxHopsExceeded { max: usize, query: String },

    /// The agent abstained due to insufficient grounding.
    #[error("agent abstained: {reason}")]
    Abstained { reason: String },

    /// A guard layer blocked the query.
    #[error("guard blocked: {0}")]
    GuardBlocked(String),
}

/// Convenience result alias.
pub type AgentResult<T> = Result<T, AgentError>;
