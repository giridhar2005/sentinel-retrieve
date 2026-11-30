//! Span-level citation generator.

use sentinel_core::ByteSpan;

/// Citation reference pointing to source document, exact lines, and text snippet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Citation {
    /// Source document URI or file path.
    pub document_uri: String,
    /// 1-based start line.
    pub line_start: usize,
    /// 1-based end line.
    pub line_end: usize,
    /// Exact text snippet cited.
    pub snippet: String,
}

impl Citation {
    /// Formats the citation as a Markdown reference link.
    #[must_use]
    pub fn to_markdown(&self) -> String {
        format!(
            "> \"{}\"\n> — [{}]({}#L{}-L{})",
            self.snippet.trim(),
            self.document_uri,
            self.document_uri,
            self.line_start,
            self.line_end
        )
    }

    /// Constructs a citation from a [`ByteSpan`].
    #[must_use]
    pub fn from_span(uri: impl Into<String>, span: &ByteSpan, text: impl Into<String>) -> Self {
        Self {
            document_uri: uri.into(),
            line_start: span.line_start,
            line_end: span.line_end,
            snippet: text.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_citation_markdown_formatting() {
        let citation = Citation {
            document_uri: "file:///docs/spec.md".to_string(),
            line_start: 14,
            line_end: 18,
            snippet: "Bounded agentic retrieval guarantees termination.".to_string(),
        };

        let md = citation.to_markdown();
        assert!(md.contains("> \"Bounded agentic retrieval guarantees termination.\""));
        assert!(md.contains("file:///docs/spec.md#L14-L18"));
    }
}
