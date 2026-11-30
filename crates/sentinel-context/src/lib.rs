//! `sentinel-context`: Token-budgeted context assembly for `SentinelRetrieve`.
//!
//! Builds LLM-ready context windows from retrieved evidence with:
//! - Greedy knapsack token budgeting (`ContextAssembler`)
//! - Static prefix formatting for cache-friendliness (`PrefixBuilder`)
//! - Ephemeral multi-hop scratchpad (`Scratchpad`)

#![deny(clippy::unwrap_used)]
#![warn(clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]

pub mod assembler;
pub mod prefix;
pub mod scratchpad;

pub use assembler::{AssembledContext, ContextAssembler};
pub use prefix::PrefixBuilder;
pub use scratchpad::Scratchpad;
