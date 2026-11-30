//! Canonical domain models and value types for `SentinelRetrieve`.

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};

/// Validated multi-tenant identifier.
///
/// Must be non-empty, <= 64 characters, and contain only alphanumeric,
/// hyphen (`-`), and underscore (`_`) characters.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TenantId(String);

impl TenantId {
    /// Maximum allowed length for a tenant identifier.
    pub const MAX_LEN: usize = 64;

    /// Validates and constructs a new [`TenantId`].
    ///
    /// # Errors
    /// Returns [`CoreError::InvalidTenantId`] if the ID is empty, too long,
    /// or contains characters other than `[a-zA-Z0-9_-]`.
    pub fn new(id: impl Into<String>) -> CoreResult<Self> {
        let raw = id.into();
        let trimmed = raw.trim();

        if trimmed.is_empty() {
            return Err(CoreError::InvalidTenantId(
                "Tenant ID cannot be empty".to_string(),
            ));
        }

        if trimmed.len() > Self::MAX_LEN {
            return Err(CoreError::InvalidTenantId(format!(
                "Tenant ID exceeds max length of {} chars",
                Self::MAX_LEN
            )));
        }

        if !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(CoreError::InvalidTenantId(format!(
                "Tenant ID '{trimmed}' contains invalid characters (allowed: [a-zA-Z0-9_-])"
            )));
        }

        Ok(Self(trimmed.to_string()))
    }

    /// Access the underlying string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TenantId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for TenantId {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

/// Strongly typed document identifier (UUID v4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DocumentId(Uuid);

impl DocumentId {
    /// Generates a new random v4 [`DocumentId`].
    #[must_use]
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    /// Wraps an existing [`Uuid`].
    #[must_use]
    pub const fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Returns the raw UUID.
    #[must_use]
    pub const fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl fmt::Display for DocumentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Default for DocumentId {
    fn default() -> Self {
        Self::generate()
    }
}

/// Strongly typed chunk identifier (UUID v4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChunkId(Uuid);

impl ChunkId {
    /// Generates a new random v4 [`ChunkId`].
    #[must_use]
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    /// Wraps an existing [`Uuid`].
    #[must_use]
    pub const fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Returns the raw UUID.
    #[must_use]
    pub const fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl fmt::Display for ChunkId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Default for ChunkId {
    fn default() -> Self {
        Self::generate()
    }
}

/// Byte and line span for exact citation mapping back to original source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByteSpan {
    /// Absolute start byte offset (inclusive).
    pub start: usize,
    /// Absolute end byte offset (exclusive).
    pub end: usize,
    /// 1-based start line index in source document.
    pub line_start: usize,
    /// 1-based end line index in source document.
    pub line_end: usize,
}

impl ByteSpan {
    /// Creates a validated [`ByteSpan`].
    ///
    /// # Errors
    /// Returns [`CoreError::InvalidSpan`] if `start > end`.
    pub fn new(start: usize, end: usize, line_start: usize, line_end: usize) -> CoreResult<Self> {
        if start > end {
            return Err(CoreError::InvalidSpan { start, end });
        }
        Ok(Self {
            start,
            end,
            line_start: line_start.max(1),
            line_end: line_end.max(line_start.max(1)),
        })
    }

    /// Returns the length in bytes.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.end - self.start
    }

    /// Returns `true` if the span covers zero bytes.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.start == self.end
    }
}

/// Arbitrary document metadata payload.
pub type Metadata = HashMap<String, serde_json::Value>;

/// Canonical ingested document record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    /// Unique document ID.
    pub id: DocumentId,
    /// Owning tenant ID.
    pub tenant_id: TenantId,
    /// Human-readable title or file name.
    pub title: String,
    /// Source URI (e.g. `file:///docs/spec.md`, `s3://bucket/key`).
    pub uri: String,
    /// Raw unchunked text content.
    pub content: String,
    /// User and extractor-provided metadata.
    pub metadata: Metadata,
    /// Ingestion timestamp.
    pub created_at: DateTime<Utc>,
}

impl Document {
    /// Constructs a new [`Document`] with generated ID and current UTC timestamp.
    #[must_use]
    pub fn new(
        tenant_id: TenantId,
        title: impl Into<String>,
        uri: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            id: DocumentId::generate(),
            tenant_id,
            title: title.into(),
            uri: uri.into(),
            content: content.into(),
            metadata: HashMap::new(),
            created_at: Utc::now(),
        }
    }
}

/// Atomic searchable chunk extracted from a [`Document`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chunk {
    /// Unique chunk ID.
    pub id: ChunkId,
    /// Parent document ID.
    pub document_id: DocumentId,
    /// Owning tenant ID (propagated for query filter isolation).
    pub tenant_id: TenantId,
    /// Zero-based sequential position within the document.
    pub chunk_index: usize,
    /// Chunk text payload.
    pub text: String,
    /// Exact byte span relative to original document content.
    pub byte_span: ByteSpan,
    /// Approximate or exact token count.
    pub token_count: usize,
    /// Inherited and chunk-specific metadata.
    pub metadata: Metadata,
}

impl Chunk {
    /// Constructs a new [`Chunk`].
    #[must_use]
    pub fn new(
        document_id: DocumentId,
        tenant_id: TenantId,
        chunk_index: usize,
        text: impl Into<String>,
        byte_span: ByteSpan,
        token_count: usize,
    ) -> Self {
        Self {
            id: ChunkId::generate(),
            document_id,
            tenant_id,
            chunk_index,
            text: text.into(),
            byte_span,
            token_count,
            metadata: HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tenant_id_validation() {
        assert!(TenantId::new("valid_tenant-123").is_ok());
        assert!(TenantId::new("").is_err());
        assert!(TenantId::new("   ").is_err());
        assert!(TenantId::new("invalid tenant with spaces").is_err());
        assert!(TenantId::new("tenant$special").is_err());

        let long_id = "a".repeat(TenantId::MAX_LEN + 1);
        assert!(TenantId::new(long_id).is_err());
    }

    #[test]
    fn test_byte_span_validation() {
        let span = ByteSpan::new(10, 25, 2, 3);
        assert!(span.is_ok());
        let span = span.expect("valid span");
        assert_eq!(span.len(), 15);
        assert!(!span.is_empty());

        let invalid = ByteSpan::new(30, 20, 1, 1);
        assert!(invalid.is_err());
    }

    #[test]
    fn test_document_and_chunk_creation() {
        let tenant = TenantId::new("team-alpha").expect("valid tenant");
        let doc = Document::new(
            tenant.clone(),
            "Architecture.md",
            "file:///docs/Architecture.md",
            "Line 1\nLine 2\nLine 3",
        );

        let span = ByteSpan::new(0, 6, 1, 1).expect("valid span");
        let chunk = Chunk::new(doc.id, tenant, 0, "Line 1", span, 2);

        assert_eq!(chunk.document_id, doc.id);
        assert_eq!(chunk.chunk_index, 0);
        assert_eq!(chunk.text, "Line 1");
    }
}
