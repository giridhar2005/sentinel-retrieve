//! `sentinel-server`: Axum REST API for `SentinelRetrieve`.
//!
//! Endpoints:
//! - `GET  /api/v1/health` — liveness probe
//! - `POST /api/v1/search` — synchronous hybrid retrieval
//! - `GET  /metrics` — Prometheus text exposition

#![deny(clippy::unwrap_used)]
#![warn(clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]

pub mod handlers;
pub mod models;
pub mod router;

pub use router::build_router;
