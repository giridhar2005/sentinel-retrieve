//! Abstention guard: refuses to synthesise an answer when evidence is too weak.
//!
//! An honest "I don't know" is better than a hallucinated answer. This guard
//! checks the grounding score of accumulated evidence and returns a typed
//! [`AbstentionDecision`] so the API layer can surface the refusal gracefully.

use crate::judge::{Sufficiency, SufficiencyJudge};
use sentinel_retrieval::fusion::SearchHit;

/// Decision from the abstention guard.
#[derive(Debug, Clone, PartialEq)]
pub enum AbstentionDecision {
    /// Evidence is sufficient — the agent may proceed to synthesise.
    Proceed,
    /// Evidence is too weak — the agent must abstain.
    Abstain {
        /// Human-readable reason for abstention.
        reason: String,
        /// Grounding score that triggered abstention (0–1).
        grounding_score: f32,
    },
}

impl AbstentionDecision {
    /// Returns `true` if the agent should abstain.
    #[must_use]
    pub fn should_abstain(&self) -> bool {
        matches!(self, Self::Abstain { .. })
    }
}

/// Guards the synthesis step by checking evidence grounding.
pub struct AbstentionGuard {
    /// Minimum fraction of key terms that must be covered to allow synthesis.
    pub min_grounding_score: f32,
    /// Minimum number of evidence chunks required.
    pub min_chunks: usize,
}

impl AbstentionGuard {
    /// Creates a new [`AbstentionGuard`].
    #[must_use]
    pub const fn new(min_grounding_score: f32, min_chunks: usize) -> Self {
        Self {
            min_grounding_score,
            min_chunks,
        }
    }

    /// Evaluates evidence against `sub_queries` and returns an [`AbstentionDecision`].
    #[must_use]
    pub fn evaluate(&self, sub_queries: &[String], evidence: &[SearchHit]) -> AbstentionDecision {
        if evidence.len() < self.min_chunks {
            return AbstentionDecision::Abstain {
                reason: format!(
                    "insufficient evidence: {} chunks retrieved, minimum is {}",
                    evidence.len(),
                    self.min_chunks
                ),
                grounding_score: 0.0,
            };
        }

        let judge = SufficiencyJudge::new(self.min_grounding_score, self.min_chunks);
        let texts: Vec<String> = evidence.iter().map(|h| h.text.clone()).collect();

        match judge.judge(sub_queries, &texts) {
            Sufficiency::Sufficient => AbstentionDecision::Proceed,
            Sufficiency::Insufficient { missing_terms } => {
                #[allow(clippy::cast_precision_loss)]
                let total_terms = sub_queries
                    .iter()
                    .flat_map(|q| q.split_whitespace())
                    .count() as f32;
                #[allow(clippy::cast_precision_loss)]
                let grounding_score = if total_terms > 0.0 {
                    1.0 - (missing_terms.len() as f32 / total_terms)
                } else {
                    1.0
                };

                AbstentionDecision::Abstain {
                    reason: format!(
                        "grounding score {:.2} below threshold {:.2}; missing terms: {}",
                        grounding_score,
                        self.min_grounding_score,
                        missing_terms.join(", ")
                    ),
                    grounding_score,
                }
            }
        }
    }
}

impl Default for AbstentionGuard {
    fn default() -> Self {
        Self::new(0.5, 1)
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
    fn test_abstain_no_evidence() {
        let guard = AbstentionGuard::default();
        let decision = guard.evaluate(&["qdrant".to_string()], &[]);
        assert!(decision.should_abstain());
    }

    #[test]
    fn test_proceed_with_good_evidence() {
        let guard = AbstentionGuard::default();
        let evidence = vec![hit(
            "doc-1",
            "qdrant is a vector database for similarity search",
        )];
        let decision = guard.evaluate(&["qdrant vector database".to_string()], &evidence);
        assert_eq!(decision, AbstentionDecision::Proceed);
    }

    #[test]
    fn test_abstain_with_weak_evidence() {
        let guard = AbstentionGuard::new(0.9, 1); // very high threshold
        let evidence = vec![hit("doc-1", "some unrelated text about cooking recipes")];
        let decision = guard.evaluate(
            &["qdrant binary quantization performance".to_string()],
            &evidence,
        );
        assert!(decision.should_abstain());
    }
}
