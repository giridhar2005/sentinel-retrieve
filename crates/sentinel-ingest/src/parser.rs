//! Document parsers for raw file formats (Markdown, CSV, code, plain text).

use std::collections::HashMap;

use crate::error::{IngestError, IngestResult};
use sentinel_core::{Document, TenantId};

/// Format-specific parsed representation of raw content.
#[derive(Debug, Clone)]
pub struct ParsedContent {
    /// Normalized text content.
    pub content: String,
    /// Extracted document-level metadata (e.g., frontmatter, CSV headers).
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Trait implemented by all file format parsers.
pub trait DocumentParser: Send + Sync {
    /// Parses raw bytes or string into a [`ParsedContent`].
    ///
    /// # Errors
    /// Returns [`IngestError::Parse`] if the raw content is malformed.
    fn parse(&self, raw: &str) -> IngestResult<ParsedContent>;
}

/// Plaintext and source code parser.
#[derive(Debug, Default, Clone, Copy)]
pub struct PlainTextParser;

impl DocumentParser for PlainTextParser {
    fn parse(&self, raw: &str) -> IngestResult<ParsedContent> {
        let mut metadata = HashMap::new();
        metadata.insert(
            "format".to_string(),
            serde_json::Value::String("plaintext".to_string()),
        );
        metadata.insert(
            "line_count".to_string(),
            serde_json::Value::from(raw.lines().count()),
        );

        Ok(ParsedContent {
            content: raw.to_string(),
            metadata,
        })
    }
}

/// Markdown parser extracting headers and block structures.
#[derive(Debug, Default, Clone, Copy)]
pub struct MarkdownParser;

impl DocumentParser for MarkdownParser {
    fn parse(&self, raw: &str) -> IngestResult<ParsedContent> {
        use pulldown_cmark::{Event, Parser, Tag, TagEnd};

        let parser = Parser::new(raw);
        let mut headers = Vec::new();
        let mut in_header = false;
        let mut current_header = String::new();

        for event in parser {
            match event {
                Event::Start(Tag::Heading { .. }) => {
                    in_header = true;
                    current_header.clear();
                }
                Event::Text(text) if in_header => {
                    current_header.push_str(&text);
                }
                Event::End(TagEnd::Heading(_)) => {
                    in_header = false;
                    if !current_header.is_empty() {
                        headers.push(serde_json::Value::String(current_header.clone()));
                    }
                }
                _ => {}
            }
        }

        let mut metadata = HashMap::new();
        metadata.insert(
            "format".to_string(),
            serde_json::Value::String("markdown".to_string()),
        );
        metadata.insert("headers".to_string(), serde_json::Value::Array(headers));

        Ok(ParsedContent {
            content: raw.to_string(),
            metadata,
        })
    }
}

/// CSV parser formatting rows into self-contained text records.
#[derive(Debug, Default, Clone, Copy)]
pub struct CsvParser;

impl DocumentParser for CsvParser {
    fn parse(&self, raw: &str) -> IngestResult<ParsedContent> {
        let mut reader = csv::Reader::from_reader(raw.as_bytes());
        let headers = reader
            .headers()
            .map_err(|e| IngestError::Parse {
                format: "csv",
                reason: e.to_string(),
            })?
            .clone();

        let mut formatted_rows = Vec::new();
        let mut row_count = 0;

        for result in reader.records() {
            let record = result.map_err(|e| IngestError::Parse {
                format: "csv",
                reason: e.to_string(),
            })?;
            row_count += 1;

            let row_str = headers
                .iter()
                .zip(record.iter())
                .map(|(h, v)| format!("{h}: {v}"))
                .collect::<Vec<_>>()
                .join(" | ");

            formatted_rows.push(row_str);
        }

        let mut metadata = HashMap::new();
        metadata.insert(
            "format".to_string(),
            serde_json::Value::String("csv".to_string()),
        );
        metadata.insert(
            "row_count".to_string(),
            serde_json::Value::from(row_count),
        );

        Ok(ParsedContent {
            content: formatted_rows.join("\n"),
            metadata,
        })
    }
}

/// Helper to ingest a parsed string into a canonical [`Document`].
pub fn create_document(
    tenant_id: TenantId,
    title: impl Into<String>,
    uri: impl Into<String>,
    parsed: ParsedContent,
) -> Document {
    let mut doc = Document::new(tenant_id, title, uri, parsed.content);
    doc.metadata = parsed.metadata;
    doc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_markdown_parser_headers() {
        let md = "# Title\n\nSome text\n\n## Subtitle\n\nMore text";
        let parser = MarkdownParser;
        let parsed = parser.parse(md).unwrap();

        assert_eq!(parsed.metadata.get("format").unwrap(), "markdown");
        let headers = parsed.metadata.get("headers").unwrap().as_array().unwrap();
        assert_eq!(headers.len(), 2);
        assert_eq!(headers[0], "Title");
        assert_eq!(headers[1], "Subtitle");
    }

    #[test]
    fn test_csv_parser() {
        let csv_data = "name,role,level\nAlice,Engineer,L5\nBob,PM,L6";
        let parser = CsvParser;
        let parsed = parser.parse(csv_data).unwrap();

        assert_eq!(parsed.metadata.get("row_count").unwrap(), 2);
        assert!(parsed.content.contains("name: Alice | role: Engineer | level: L5"));
    }
}
