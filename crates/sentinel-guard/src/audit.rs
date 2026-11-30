//! HMAC-SHA256 signed audit log for security-relevant events.
//!
//! Each [`AuditEvent`] is serialised to JSON then signed with a shared HMAC key.
//! The signature is included in the event so downstream consumers can verify
//! the log has not been tampered with.

use std::time::SystemTime;

use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::error::{GuardError, GuardResult};

type HmacSha256 = Hmac<Sha256>;

/// Action categories for audit events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    /// A query was submitted for retrieval.
    QuerySubmitted,
    /// A query was blocked by injection detection.
    InjectionBlocked,
    /// A query was flagged as suspicious.
    InjectionSuspicious,
    /// A result was stripped due to ACL violation.
    AclViolation,
    /// PII was detected and scrubbed from a result.
    PiiScrubbed,
    /// The agentic loop was invoked.
    AgentLoopInvoked,
    /// The agent abstained from answering.
    AgentAbstained,
}

/// A tamper-evident audit event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    /// Unix timestamp milliseconds (UTC).
    pub timestamp_ms: u64,
    /// Tenant that triggered the event.
    pub tenant_id: String,
    /// Action performed.
    pub action: AuditAction,
    /// Free-form detail string.
    pub detail: String,
    /// HMAC-SHA256 hex signature of the JSON payload (without this field).
    pub signature: String,
}

impl AuditEvent {
    /// Builds and signs an [`AuditEvent`].
    ///
    /// # Errors
    /// Returns [`GuardError::AuditSigning`] if HMAC construction fails.
    pub fn new(
        tenant_id: impl Into<String>,
        action: AuditAction,
        detail: impl Into<String>,
        signing_key: &[u8],
    ) -> GuardResult<Self> {
        let timestamp_ms = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let timestamp_ms = u64::try_from(timestamp_ms).unwrap_or(u64::MAX);

        let tenant_id = tenant_id.into();
        let detail = detail.into();

        // Build the unsigned payload for signing
        let unsigned = serde_json::json!({
            "timestamp_ms": timestamp_ms,
            "tenant_id": &tenant_id,
            "action": &action,
            "detail": &detail,
        });
        let canonical = serde_json::to_string(&unsigned)
            .map_err(|e| GuardError::AuditSigning(e.to_string()))?;

        let mut mac = HmacSha256::new_from_slice(signing_key)
            .map_err(|e| GuardError::AuditSigning(e.to_string()))?;
        mac.update(canonical.as_bytes());
        let signature = hex::encode(mac.finalize().into_bytes());

        Ok(Self {
            timestamp_ms,
            tenant_id,
            action,
            detail,
            signature,
        })
    }

    /// Verifies this event's signature against `signing_key`.
    ///
    /// # Errors
    /// Returns `Err` if signature verification fails.
    pub fn verify(&self, signing_key: &[u8]) -> GuardResult<()> {
        let unsigned = serde_json::json!({
            "timestamp_ms": self.timestamp_ms,
            "tenant_id": &self.tenant_id,
            "action": &self.action,
            "detail": &self.detail,
        });
        let canonical = serde_json::to_string(&unsigned)
            .map_err(|e| GuardError::AuditSigning(e.to_string()))?;

        let mut mac = HmacSha256::new_from_slice(signing_key)
            .map_err(|e| GuardError::AuditSigning(e.to_string()))?;
        mac.update(canonical.as_bytes());
        let expected = hex::encode(mac.finalize().into_bytes());

        if expected == self.signature {
            Ok(())
        } else {
            Err(GuardError::AuditSigning("signature mismatch".to_string()))
        }
    }
}

/// Wraps a signing key and provides ergonomic audit event creation.
#[derive(Clone)]
pub struct AuditLogger {
    signing_key: Vec<u8>,
}

impl AuditLogger {
    /// Creates a new [`AuditLogger`] with the provided HMAC signing key.
    #[must_use]
    pub fn new(signing_key: impl Into<Vec<u8>>) -> Self {
        Self {
            signing_key: signing_key.into(),
        }
    }

    /// Logs and returns a signed [`AuditEvent`].
    ///
    /// # Errors
    /// Propagates signing errors from [`AuditEvent::new`].
    pub fn log(
        &self,
        tenant_id: impl Into<String>,
        action: AuditAction,
        detail: impl Into<String>,
    ) -> GuardResult<AuditEvent> {
        let event = AuditEvent::new(tenant_id, action, detail, &self.signing_key)?;
        tracing::info!(
            tenant = %event.tenant_id,
            action = ?event.action,
            detail = %event.detail,
            sig = %&event.signature[..8],
            "audit"
        );
        Ok(event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_KEY: &[u8] = b"test-signing-key-32-bytes-padded";

    #[test]
    fn test_audit_sign_and_verify() {
        let event = AuditEvent::new(
            "acme",
            AuditAction::QuerySubmitted,
            "query: what is RAG?",
            TEST_KEY,
        )
        .expect("audit event creation should succeed");

        assert!(!event.signature.is_empty());
        assert!(event.verify(TEST_KEY).is_ok());
    }

    #[test]
    fn test_audit_tamper_detection() {
        let mut event = AuditEvent::new(
            "acme",
            AuditAction::QuerySubmitted,
            "query: what is RAG?",
            TEST_KEY,
        )
        .expect("audit event creation should succeed");

        // Tamper with the detail
        event.detail = "TAMPERED".to_string();
        assert!(event.verify(TEST_KEY).is_err());
    }

    #[test]
    fn test_audit_logger() {
        let logger = AuditLogger::new(TEST_KEY);
        let event = logger
            .log(
                "acme",
                AuditAction::InjectionBlocked,
                "matched pattern `ignore_prev`",
            )
            .expect("logger should succeed");
        assert_eq!(event.tenant_id, "acme");
        assert!(event.verify(TEST_KEY).is_ok());
    }
}
