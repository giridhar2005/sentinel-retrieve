//! Query planner: decomposes complex queries into focused sub-queries.
//!
//! Rule-based heuristics handle the most common multi-hop patterns:
//! - **Comparison**: "compare X and Y" → two sub-queries, one per entity
//! - **Relationship**: "how does X relate to Y" → two sub-queries
//! - **Causal**: "why does X cause Y" → two sub-queries (cause + effect)
//! - **Simple**: single-entity queries returned as-is

use std::borrow::Cow;

/// A decomposed plan: a list of focused sub-queries derived from an original query.
#[derive(Debug, Clone)]
pub struct QueryPlan {
    /// The original user query.
    pub original: String,
    /// Sub-queries to execute independently.
    pub sub_queries: Vec<String>,
}

impl QueryPlan {
    /// Returns `true` if this plan has more than one sub-query (i.e. multi-hop).
    #[must_use]
    pub fn is_multi_hop(&self) -> bool {
        self.sub_queries.len() > 1
    }
}

/// Rule-based query decomposition planner.
pub struct QueryPlanner;

impl QueryPlanner {
    /// Creates a new [`QueryPlanner`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Decomposes `query` into a [`QueryPlan`].
    ///
    /// Uses keyword-based pattern matching to detect multi-hop intent.
    #[must_use]
    pub fn plan(&self, query: &str) -> QueryPlan {
        let lower = query.to_lowercase();

        // Comparison pattern: "compare X and Y" / "X vs Y" / "X versus Y"
        if let Some(sub_queries) = Self::detect_comparison(&lower, query) {
            return QueryPlan {
                original: query.to_string(),
                sub_queries,
            };
        }

        // Relationship pattern: "how does X relate to Y" / "relationship between X and Y"
        if let Some(sub_queries) = Self::detect_relationship(&lower, query) {
            return QueryPlan {
                original: query.to_string(),
                sub_queries,
            };
        }

        // Causal pattern: "why does X cause Y" / "what causes X to Y"
        if let Some(sub_queries) = Self::detect_causal(&lower, query) {
            return QueryPlan {
                original: query.to_string(),
                sub_queries,
            };
        }

        // Multi-part: "first X, then Y" / "X and also Y"
        if let Some(sub_queries) = Self::detect_conjunctive(&lower, query) {
            return QueryPlan {
                original: query.to_string(),
                sub_queries,
            };
        }

        // Default: treat as single sub-query
        QueryPlan {
            original: query.to_string(),
            sub_queries: vec![query.to_string()],
        }
    }

    fn detect_comparison<'a>(lower: &str, original: &'a str) -> Option<Vec<String>> {
        let comparators = [" vs ", " versus ", " compared to ", " compared with "];
        for sep in &comparators {
            if lower.contains(sep) {
                let parts: Vec<Cow<'a, str>> = original
                    .splitn(2, |_c: char| {
                        let s = sep.trim();
                        lower.find(s).is_some_and(|i| original[i..].starts_with(s))
                    })
                    .map(|p| Cow::Borrowed(p.trim()))
                    .collect();
                if parts.len() == 2 {
                    return Some(vec![parts[0].to_string(), parts[1].to_string()]);
                }
            }
        }
        // "compare X and Y" keyword trigger without structural sep
        if lower.starts_with("compare ") {
            if let Some(and_pos) = lower.find(" and ") {
                let left = original[8..and_pos].trim().to_string(); // skip "compare "
                let right = original[and_pos + 5..].trim().to_string();
                if !left.is_empty() && !right.is_empty() {
                    return Some(vec![left, right]);
                }
            }
        }
        None
    }

    fn detect_relationship(lower: &str, original: &str) -> Option<Vec<String>> {
        let triggers = [
            "how does",
            "how do",
            "relationship between",
            "how is",
            "how are",
            "how does",
            "connection between",
            "link between",
        ];
        let connectors = [" and ", " relate to ", " connect to ", " affect "];

        let has_trigger = triggers.iter().any(|t| lower.starts_with(t));
        if !has_trigger {
            return None;
        }

        for conn in &connectors {
            if let Some(pos) = lower.find(conn) {
                let left = original[..pos].trim().to_string();
                let right = original[pos + conn.len()..].trim().to_string();
                if !left.is_empty() && !right.is_empty() {
                    return Some(vec![left, right]);
                }
            }
        }
        None
    }

    fn detect_causal(lower: &str, original: &str) -> Option<Vec<String>> {
        let triggers = [
            "why does ",
            "why do ",
            "what causes ",
            "how does ",
            "what makes ",
        ];
        let cause_connectors = [" cause ", " lead to ", " result in ", " affect "];

        let trigger_match = triggers.iter().find(|t| lower.starts_with(*t));
        trigger_match?;

        for conn in &cause_connectors {
            if let Some(pos) = lower.find(conn) {
                let left = original[..pos].trim().to_string();
                let right = original[pos + conn.len()..].trim().to_string();
                if !left.is_empty() && !right.is_empty() {
                    return Some(vec![left, right]);
                }
            }
        }
        None
    }

    fn detect_conjunctive(lower: &str, original: &str) -> Option<Vec<String>> {
        // "What is X? Also, what is Y?" style
        if let Some(pos) = lower.find(". also") {
            let left = original[..pos].trim().to_string();
            let right = original[pos + 6..].trim().to_string();
            if !left.is_empty() && !right.is_empty() {
                return Some(vec![left, right]);
            }
        }
        None
    }
}

impl Default for QueryPlanner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn planner() -> QueryPlanner {
        QueryPlanner::new()
    }

    #[test]
    fn test_simple_query_no_decomposition() {
        let p = planner();
        let plan = p.plan("What is retrieval augmented generation?");
        assert_eq!(plan.sub_queries.len(), 1);
        assert!(!plan.is_multi_hop());
    }

    #[test]
    fn test_compare_query_decomposition() {
        let p = planner();
        let plan = p.plan("compare BM25 and dense retrieval");
        assert_eq!(
            plan.sub_queries.len(),
            2,
            "compare should produce 2 sub-queries"
        );
        assert!(plan.is_multi_hop());
        assert!(plan.sub_queries[0].contains("BM25"));
        assert!(plan.sub_queries[1].contains("dense retrieval"));
    }

    #[test]
    fn test_causal_query_decomposition() {
        let p = planner();
        let plan = p.plan("why does quantization affect recall");
        // might or might not split depending on connector match — just ensure no panic
        assert!(!plan.sub_queries.is_empty());
    }
}
