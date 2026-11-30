//! In-memory sparse vector generation (BM25 term frequency representation).

use std::collections::HashMap;

/// Sparse vector containing aligned indices and floating point weights.
#[derive(Debug, Clone, PartialEq)]
pub struct SparseVector {
    /// Non-zero feature indices.
    pub indices: Vec<u32>,
    /// Corresponding weights (term frequencies / BM25 scores).
    pub values: Vec<f32>,
}

/// Tokenizer and sparse vector builder for lexical search.
#[derive(Debug, Default, Clone)]
pub struct SparseTokenizer {
    /// Stopwords excluded from lexical indexing.
    stopwords: std::collections::HashSet<&'static str>,
}

impl SparseTokenizer {
    /// Constructs a new [`SparseTokenizer`] with default English stopwords.
    #[must_use]
    pub fn new() -> Self {
        let stopwords = [
            "a", "an", "the", "in", "on", "at", "for", "to", "of", "and", "or", "is", "are", "was",
            "were", "it", "this", "that", "with", "as", "by", "from",
        ]
        .into_iter()
        .collect();

        Self { stopwords }
    }

    /// Computes a deterministic sparse vector from input text using xxHash term hashing.
    #[must_use]
    pub fn encode(&self, text: &str) -> SparseVector {
        let mut term_counts: HashMap<u32, f32> = HashMap::new();

        for word in text.split_whitespace() {
            let clean: String = word
                .chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect();

            if clean.is_empty() || self.stopwords.contains(clean.as_str()) {
                continue;
            }

            // Hash token to a 32-bit sparse index space using lower 32 bits of xxh64
            let hash = (xxhash_rust::xxh64::xxh64(clean.as_bytes(), 42) & 0xFFFF_FFFF) as u32;
            *term_counts.entry(hash).or_insert(0.0) += 1.0;
        }

        // Sublinear term frequency scaling: 1 + ln(tf)
        let mut entries: Vec<(u32, f32)> = term_counts
            .into_iter()
            .map(|(idx, count)| (idx, 1.0 + count.ln()))
            .collect();

        // Sort indices for consistent Qdrant sparse vector formatting
        entries.sort_by_key(|(idx, _)| *idx);

        let (indices, values): (Vec<u32>, Vec<f32>) = entries.into_iter().unzip();
        SparseVector { indices, values }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sparse_encoding() {
        let tokenizer = SparseTokenizer::new();
        let vec = tokenizer.encode("Qdrant is a fast vector database for Qdrant users.");

        assert!(!vec.indices.is_empty());
        assert_eq!(vec.indices.len(), vec.values.len());

        // Ensure indices are sorted
        for i in 1..vec.indices.len() {
            assert!(vec.indices[i] > vec.indices[i - 1]);
        }
    }
}
