//! `sentinel-guard`: Security guardrails for `SentinelRetrieve`.
//!
//! Layers: prompt injection detection, PII scrubbing, ACL enforcement, HMAC audit log.

#![deny(clippy::unwrap_used)]
#![warn(clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]

pub mod acl;
pub mod audit;
pub mod error;
pub mod injection;
pub mod pii;

pub use acl::TenantGuard;
pub use audit::{AuditEvent, AuditLogger};
pub use error::{GuardError, GuardResult};
pub use injection::{InjectionDetector, InjectionVerdict};
pub use pii::PiiScrubber;
