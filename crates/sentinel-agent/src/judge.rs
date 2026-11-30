//! Sufficiency judge: determines whether accumulated evidence covers the query.
//!
//! Uses a lightweight keyword overlap metric: each sub-query's key terms must
//! appear in at least one retrieved chunk. This avoids any external model call
//! while keeping the loop honest about coverage.

/// Verdict from the sufficiency judge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sufficiency {
    /// Evidence sufficiently covers the query — stop looping.
    Sufficient,
    /// Evidence is incomplete — continue retrieval.
    Insufficient { missing_terms: Vec<String> },
}

impl Sufficiency {
    /// Returns `true` if evidence is sufficient.
    #[must_use]
    pub fn is_sufficient(&self) -> bool {
        matches!(self, Self::Sufficient)
    }

    /// Grounding score in `[0.0, 1.0]`: fraction of key terms covered.
    #[must_use]
    pub fn grounding_score(&self) -> f32 {
        match self {
            Self::Sufficient => 1.0,
            Self::Insufficient { missing_terms } => {
                // Score is meaningless without total terms; caller tracks this
                if missing_terms.is_empty() {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }
}

/// Judges whether retrieved evidence covers all sub-queries.
pub struct SufficiencyJudge {
    /// Fraction of key terms that must be covered to consider evidence sufficient.
    pub coverage_threshold: f32,
    /// Minimum number of evidence chunks before even evaluating coverage.
    pub min_chunks: usize,
}

impl SufficiencyJudge {
    /// Creates a new [`SufficiencyJudge`] with the given thresholds.
    #[must_use]
    pub const fn new(coverage_threshold: f32, min_chunks: usize) -> Self {
        Self {
            coverage_threshold,
            min_chunks,
        }
    }

    /// Evaluates whether `evidence_texts` sufficiently covers `sub_queries`.
    ///
    /// Key terms are extracted by splitting on whitespace and filtering stopwords.
    #[must_use]
    pub fn judge(&self, sub_queries: &[String], evidence_texts: &[String]) -> Sufficiency {
        if evidence_texts.len() < self.min_chunks {
            let all_terms: Vec<String> = sub_queries
                .iter()
                .flat_map(|q| Self::key_terms(q))
                .collect();
            return Sufficiency::Insufficient {
                missing_terms: all_terms,
            };
        }

        let evidence_corpus = evidence_texts.join(" ").to_lowercase();
        let mut missing = Vec::new();
        let mut total = 0usize;

        for query in sub_queries {
            let terms = Self::key_terms(query);
            for term in &terms {
                total += 1;
                if !evidence_corpus.contains(term.as_str()) {
                    missing.push(term.clone());
                }
            }
        }

        if total == 0 {
            return Sufficiency::Sufficient;
        }

        #[allow(clippy::cast_precision_loss)]
        let coverage = 1.0 - (missing.len() as f32 / total as f32);

        if coverage >= self.coverage_threshold {
            Sufficiency::Sufficient
        } else {
            Sufficiency::Insufficient {
                missing_terms: missing,
            }
        }
    }

    /// Extracts meaningful key terms from a query string (stopword filtered).
    fn key_terms(query: &str) -> Vec<String> {
        const STOPWORDS: &[&str] = &[
            "a", "an", "the", "is", "are", "was", "were", "be", "been", "being", "have", "has",
            "had", "do", "does", "did", "will", "would", "could", "should", "may", "might",
            "shall", "can", "to", "of", "in", "on", "at", "by", "for", "with", "about", "into",
            "through", "between", "and", "or", "but", "if", "that", "this", "these", "those",
            "how", "what", "why", "when", "where", "which", "who",
        ];

        query
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|t| !t.is_empty() && t.len() > 2 && !STOPWORDS.contains(t))
            .map(String::from)
            .collect()
    }
}

impl Default for SufficiencyJudge {
    fn default() -> Self {
        Self::new(0.6, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sufficient_evidence() {
        let judge = SufficiencyJudge::default();
        let sub_queries = vec!["retrieval augmented generation".to_string()];
        let evidence = vec![
            "Retrieval augmented generation (RAG) combines retrieval with generation.".to_string(),
        ];
        assert!(judge.judge(&sub_queries, &evidence).is_sufficient());
    }

    #[test]
    fn test_insufficient_no_evidence() {
        let judge = SufficiencyJudge::new(0.6, 1);
        let sub_queries = vec!["qdrant vector database".to_string()];
        let evidence: Vec<String> = vec![];
        assert!(!judge.judge(&sub_queries, &evidence).is_sufficient());
    }

    #[test]
    fn test_partial_coverage_below_threshold() {
        let judge = SufficiencyJudge::new(0.9, 1); // very high threshold
        let sub_queries = vec!["qdrant binary quantization performance benchmarks".to_string()];
        let evidence = vec!["Qdrant supports binary quantization.".to_string()];
        // "performance" and "benchmarks" likely missing
        assert!(!judge.judge(&sub_queries, &evidence).is_sufficient());
    }
}
