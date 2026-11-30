//! Document and chunk deduplication using xxHash64.

use std::collections::HashSet;
use xxhash_rust::xxh64::xxh64;

use sentinel_core::Chunk;

/// Deduplication engine maintaining a set of content fingerprints.
#[derive(Debug, Default)]
pub struct ContentDeduplicator {
    seen_hashes: HashSet<u64>,
}

impl ContentDeduplicator {
    /// Creates an empty [`ContentDeduplicator`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            seen_hashes: HashSet::new(),
        }
    }

    /// Computes the 64-bit non-cryptographic hash of normalized text.
    #[must_use]
    pub fn compute_hash(text: &str) -> u64 {
        let normalized = text.trim();
        xxh64(normalized.as_bytes(), 0)
    }

    /// Checks if content has been seen. If unseen, marks it as seen and returns `false`.
    /// Returns `true` if it was already present (duplicate).
    pub fn is_duplicate(&mut self, text: &str) -> bool {
        let hash = Self::compute_hash(text);
        !self.seen_hashes.insert(hash)
    }

    /// Filters a batch of chunks, keeping only unique chunks.
    pub fn filter_unique(&mut self, chunks: Vec<Chunk>) -> (Vec<Chunk>, usize) {
        let mut unique = Vec::with_capacity(chunks.len());
        let mut duplicates_count = 0;

        for chunk in chunks {
            if self.is_duplicate(&chunk.text) {
                duplicates_count += 1;
            } else {
                unique.push(chunk);
            }
        }

        (unique, duplicates_count)
    }

    /// Total unique items tracked.
    #[must_use]
    pub fn len(&self) -> usize {
        self.seen_hashes.len()
    }

    /// Returns `true` if no hashes are tracked.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.seen_hashes.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentinel_core::{ByteSpan, Chunk, DocumentId, TenantId};

    #[test]
    fn test_dedup_hashes() {
        let mut dedup = ContentDeduplicator::new();
        assert!(!dedup.is_duplicate("Hello world"));
        assert!(dedup.is_duplicate("Hello world"));
        assert!(dedup.is_duplicate("  Hello world  "));
        assert!(!dedup.is_duplicate("Different content"));
    }

    #[test]
    fn test_filter_unique_chunks() {
        let mut dedup = ContentDeduplicator::new();
        let doc_id = DocumentId::generate();
        let tenant = TenantId::new("tenant-1").unwrap();
        let span = ByteSpan::new(0, 5, 1, 1).unwrap();

        let c1 = Chunk::new(doc_id, tenant.clone(), 0, "alpha", span, 1);
        let c2 = Chunk::new(doc_id, tenant.clone(), 1, "alpha", span, 1);
        let c3 = Chunk::new(doc_id, tenant, 2, "beta", span, 1);

        let (unique, dup_count) = dedup.filter_unique(vec![c1, c2, c3]);
        assert_eq!(unique.len(), 2);
        assert_eq!(dup_count, 1);
        assert_eq!(unique[0].text, "alpha");
        assert_eq!(unique[1].text, "beta");
    }
}
