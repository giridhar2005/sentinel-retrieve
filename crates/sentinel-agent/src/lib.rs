//! `sentinel-agent`: Agentic multi-hop retrieval loop for `SentinelRetrieve`.
//!
//! Implements a bounded step-count loop that:
//! 1. Decomposes a query into sub-queries ([`QueryPlanner`])
//! 2. Retrieves evidence for each sub-query
//! 3. Judges sufficiency of accumulated evidence ([`SufficiencyJudge`])
//! 4. Loops (up to `MAX_HOPS`) until sufficient or exhausted
//! 5. Abstains explicitly when grounding is too weak ([`AbstentionGuard`])

#![deny(clippy::unwrap_used)]
#![warn(clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]

pub mod abstain;
pub mod error;
pub mod judge;
pub mod loop_state;
pub mod planner;

pub use abstain::AbstentionGuard;
pub use error::{AgentError, AgentResult};
pub use judge::SufficiencyJudge;
pub use loop_state::{AgentLoopState, LoopOutcome};
pub use planner::QueryPlanner;
