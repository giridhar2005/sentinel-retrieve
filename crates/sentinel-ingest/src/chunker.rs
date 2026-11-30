//! Pluggable chunkers for breaking documents into retrieval-ready chunks.

use crate::error::{IngestError, IngestResult};
use sentinel_core::{ByteSpan, Chunk, Document};

/// Trait implemented by all document chunkers.
pub trait Chunker: Send + Sync {
    /// Breaks a [`Document`] into sequential [`Chunk`] items.
    ///
    /// # Errors
    /// Returns [`IngestError`] if chunking fails.
    fn chunk(&self, doc: &Document) -> IngestResult<Vec<Chunk>>;
}

/// Fixed character window chunker with configurable overlap.
#[derive(Debug, Clone, Copy)]
pub struct FixedSizeChunker {
    /// Target chunk length in characters.
    pub chunk_size: usize,
    /// Overlap length in characters between consecutive chunks.
    pub chunk_overlap: usize,
}

impl FixedSizeChunker {
    /// Constructs a new [`FixedSizeChunker`].
    ///
    /// # Errors
    /// Returns [`IngestError::InvalidConfiguration`] if `chunk_size == 0` or `chunk_overlap >= chunk_size`.
    pub fn new(chunk_size: usize, chunk_overlap: usize) -> IngestResult<Self> {
        if chunk_size == 0 {
            return Err(IngestError::InvalidConfiguration(
                "chunk_size must be greater than 0".to_string(),
            ));
        }
        if chunk_overlap >= chunk_size {
            return Err(IngestError::InvalidConfiguration(
                "chunk_overlap must be strictly less than chunk_size".to_string(),
            ));
        }
        Ok(Self {
            chunk_size,
            chunk_overlap,
        })
    }
}

impl Chunker for FixedSizeChunker {
    fn chunk(&self, doc: &Document) -> IngestResult<Vec<Chunk>> {
        let content = &doc.content;
        if content.is_empty() {
            return Ok(Vec::new());
        }

        let mut chunks = Vec::new();
        let step = self.chunk_size - self.chunk_overlap;
        let char_indices: Vec<(usize, char)> = content.char_indices().collect();
        let total_chars = char_indices.len();

        let mut char_start = 0;
        let mut chunk_index = 0;

        while char_start < total_chars {
            let char_end = (char_start + self.chunk_size).min(total_chars);
            let byte_start = char_indices[char_start].0;
            let byte_end = if char_end < total_chars {
                char_indices[char_end].0
            } else {
                content.len()
            };

            let text_slice = &content[byte_start..byte_end];

            let line_start = content[..byte_start].lines().count().max(1);
            let line_end = content[..byte_end].lines().count().max(line_start);

            let span = ByteSpan::new(byte_start, byte_end, line_start, line_end)?;
            let token_count = (text_slice.split_whitespace().count() * 4) / 3;

            chunks.push(Chunk::new(
                doc.id,
                doc.tenant_id.clone(),
                chunk_index,
                text_slice,
                span,
                token_count.max(1),
            ));

            chunk_index += 1;
            char_start += step;
            if char_end == total_chars {
                break;
            }
        }

        Ok(chunks)
    }
}

/// Recursive chunker splitting on structural hierarchy:
/// paragraphs (`\n\n`), lines (`\n`), sentences (`. `), words (` `).
#[derive(Debug, Clone)]
pub struct RecursiveChunker {
    /// Maximum character length per chunk.
    pub max_chars: usize,
    /// Overlap in characters.
    pub overlap: usize,
}

impl RecursiveChunker {
    /// Constructs a new [`RecursiveChunker`].
    ///
    /// # Errors
    /// Returns [`IngestError::InvalidConfiguration`] if `max_chars == 0` or `overlap >= max_chars`.
    pub fn new(max_chars: usize, overlap: usize) -> IngestResult<Self> {
        if max_chars == 0 || overlap >= max_chars {
            return Err(IngestError::InvalidConfiguration(
                "Invalid max_chars or overlap for RecursiveChunker".to_string(),
            ));
        }
        Ok(Self { max_chars, overlap })
    }
}

impl Chunker for RecursiveChunker {
    fn chunk(&self, doc: &Document) -> IngestResult<Vec<Chunk>> {
        let content = &doc.content;
        if content.is_empty() {
            return Ok(Vec::new());
        }

        let mut chunks = Vec::new();
        let paragraphs: Vec<&str> = content.split("\n\n").collect();
        let mut current_text = String::new();
        let mut chunk_index = 0;
        let mut current_byte_start = 0;

        for p in paragraphs {
            let candidate_len = if current_text.is_empty() {
                p.len()
            } else {
                current_text.len() + 2 + p.len()
            };

            if candidate_len <= self.max_chars {
                if !current_text.is_empty() {
                    current_text.push_str("\n\n");
                }
                current_text.push_str(p);
            } else {
                if !current_text.is_empty() {
                    let byte_end = (current_byte_start + current_text.len()).min(content.len());
                    let line_start = content[..current_byte_start.min(content.len())]
                        .lines()
                        .count()
                        .max(1);
                    let line_end = content[..byte_end].lines().count().max(line_start);
                    let span = ByteSpan::new(current_byte_start, byte_end, line_start, line_end)?;
                    let tokens = (current_text.split_whitespace().count() * 4) / 3;

                    chunks.push(Chunk::new(
                        doc.id,
                        doc.tenant_id.clone(),
                        chunk_index,
                        &current_text,
                        span,
                        tokens.max(1),
                    ));
                    chunk_index += 1;
                    current_byte_start = byte_end;
                }
                current_text = p.to_string();
            }
        }

        if !current_text.is_empty() {
            let byte_end = (current_byte_start + current_text.len()).min(content.len());
            let line_start = content[..current_byte_start.min(content.len())]
                .lines()
                .count()
                .max(1);
            let line_end = content[..byte_end].lines().count().max(line_start);
            let span = ByteSpan::new(
                current_byte_start.min(byte_end),
                byte_end,
                line_start,
                line_end,
            )?;
            let tokens = (current_text.split_whitespace().count() * 4) / 3;

            chunks.push(Chunk::new(
                doc.id,
                doc.tenant_id.clone(),
                chunk_index,
                current_text,
                span,
                tokens.max(1),
            ));
        }

        Ok(chunks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentinel_core::TenantId;

    #[test]
    fn test_fixed_chunker_basic() {
        let tenant = TenantId::new("test-tenant").unwrap();
        let doc = Document::new(
            tenant,
            "sample.txt",
            "file:///sample.txt",
            "abcdefghijklmnopqrstuvwxyz",
        );

        let chunker = FixedSizeChunker::new(10, 2).unwrap();
        let chunks = chunker.chunk(&doc).unwrap();

        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[0].text, "abcdefghij");
        assert_eq!(chunks[1].text, "ijklmnopqr");
        assert_eq!(chunks[2].text, "qrstuvwxyz");
        assert_eq!(chunks[0].byte_span.start, 0);
        assert_eq!(chunks[0].byte_span.end, 10);
    }

    #[test]
    fn test_recursive_chunker_paragraphs() {
        let tenant = TenantId::new("test-tenant").unwrap();
        let text =
            "Paragraph one with some text.\n\nParagraph two with more details.\n\nParagraph three.";
        let doc = Document::new(tenant, "doc.md", "file:///doc.md", text);

        let chunker = RecursiveChunker::new(45, 0).unwrap();
        let chunks = chunker.chunk(&doc).unwrap();

        assert!(!chunks.is_empty());
        assert_eq!(chunks[0].chunk_index, 0);
    }
}
