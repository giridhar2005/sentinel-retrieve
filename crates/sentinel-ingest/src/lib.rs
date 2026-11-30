//! `SentinelIngest` — parallel document ingestion, parsers, and chunkers.

#![warn(missing_docs)]
#![warn(clippy::pedantic)]
#![deny(clippy::unwrap_used)]

pub mod chunker;
pub mod dedup;
pub mod error;
pub mod parser;
pub mod pipeline;

pub use chunker::{Chunker, FixedSizeChunker, RecursiveChunker};
pub use dedup::ContentDeduplicator;
pub use error::{IngestError, IngestResult};
pub use parser::{
    create_document, CsvParser, DocumentParser, MarkdownParser, ParsedContent, PlainTextParser,
};
pub use pipeline::{IngestionPipeline, IngestionStats, PipelineConfig};
