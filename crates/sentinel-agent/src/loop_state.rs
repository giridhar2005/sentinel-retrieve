//! Agent loop state machine with bounded hop count.
//!
//! [`AgentLoopState`] tracks accumulated evidence across retrieval hops and
//! enforces a hard cap (`MAX_HOPS = 5`) to prevent infinite loops.

use sentinel_retrieval::fusion::SearchHit;

use crate::judge::{Sufficiency, SufficiencyJudge};

/// Maximum number of retrieval hops before the loop terminates.
pub const MAX_HOPS: usize = 5;

/// Outcome of a completed agentic loop.
#[derive(Debug, Clone)]
pub enum LoopOutcome {
    /// Loop found sufficient evidence within the hop limit.
    Sufficient {
        /// All evidence chunks accumulated across all hops.
        evidence: Vec<SearchHit>,
        /// Number of hops taken.
        hops: usize,
    },
    /// Loop exhausted hop budget without sufficient evidence.
    Exhausted {
        /// Best evidence accumulated (may be partial).
        evidence: Vec<SearchHit>,
        /// Terms still missing at termination.
        missing_terms: Vec<String>,
    },
}

/// Mutable state for one agentic retrieval loop execution.
#[derive(Debug)]
pub struct AgentLoopState {
    /// Evidence accumulated across all hops.
    pub evidence: Vec<SearchHit>,
    /// Current hop index (0-based).
    pub hop: usize,
    /// Maximum hops allowed.
    pub max_hops: usize,
}

impl AgentLoopState {
    /// Creates a new [`AgentLoopState`] with the given hop limit.
    #[must_use]
    pub fn new(max_hops: usize) -> Self {
        Self {
            evidence: Vec::new(),
            hop: 0,
            max_hops,
        }
    }

    /// Returns `true` if the loop has exhausted its hop budget.
    #[must_use]
    pub fn is_exhausted(&self) -> bool {
        self.hop >= self.max_hops
    }

    /// Appends new hits to the accumulated evidence (deduplicating by ID).
    pub fn accumulate(&mut self, new_hits: Vec<SearchHit>) {
        for hit in new_hits {
            if !self.evidence.iter().any(|e| e.id == hit.id) {
                self.evidence.push(hit);
            }
        }
        self.hop += 1;
    }

    /// Evaluates current evidence against sub-queries and returns the [`LoopOutcome`].
    #[must_use]
    pub fn evaluate(self, sub_queries: &[String], judge: &SufficiencyJudge) -> LoopOutcome {
        let texts: Vec<String> = self.evidence.iter().map(|h| h.text.clone()).collect();
        match judge.judge(sub_queries, &texts) {
            Sufficiency::Sufficient => LoopOutcome::Sufficient {
                evidence: self.evidence,
                hops: self.hop,
            },
            Sufficiency::Insufficient { missing_terms } => LoopOutcome::Exhausted {
                evidence: self.evidence,
                missing_terms,
            },
        }
    }
}

impl Default for AgentLoopState {
    fn default() -> Self {
        Self::new(MAX_HOPS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentinel_retrieval::fusion::SearchHit;

    fn hit(id: &str, text: &str) -> SearchHit {
        SearchHit {
            id: id.to_string(),
            score: 1.0,
            text: text.to_string(),
            span_str: None,
        }
    }

    #[test]
    fn test_accumulate_deduplicates() {
        let mut state = AgentLoopState::default();
        state.accumulate(vec![hit("doc-1", "qdrant vector database")]);
        state.accumulate(vec![
            hit("doc-1", "qdrant vector database"),
            hit("doc-2", "binary quantization"),
        ]);
        assert_eq!(state.evidence.len(), 2);
        assert_eq!(state.hop, 2);
    }

    #[test]
    fn test_exhaustion_flag() {
        let mut state = AgentLoopState::new(2);
        state.accumulate(vec![hit("a", "text a")]);
        state.accumulate(vec![hit("b", "text b")]);
        assert!(state.is_exhausted());
    }

    #[test]
    fn test_evaluate_sufficient() {
        let mut state = AgentLoopState::default();
        state.accumulate(vec![hit(
            "doc-1",
            "retrieval augmented generation combines retrieval with generation",
        )]);
        let judge = SufficiencyJudge::default();
        let outcome = state.evaluate(&["retrieval augmented generation".to_string()], &judge);
        assert!(matches!(outcome, LoopOutcome::Sufficient { .. }));
    }
}
