//! `SentinelRetrieval` — hybrid retrieval, Reciprocal Rank Fusion, and citations.

#![warn(missing_docs)]
#![warn(clippy::pedantic)]
#![deny(clippy::unwrap_used)]

pub mod citation;
pub mod engine;
pub mod error;
pub mod fusion;
pub mod mock;

pub use citation::Citation;
pub use engine::{RetrievalEngine, SearchOptions};
pub use error::{RetrievalError, RetrievalResult};
pub use fusion::{ReciprocalRankFusion, SearchHit};
pub use mock::{MockPoint, MockVectorEngine};
