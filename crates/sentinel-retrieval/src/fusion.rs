//! Reciprocal Rank Fusion (RRF) combining multiple ranked candidate lists.

use std::collections::HashMap;

/// A scored search result item.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    /// Unique point or chunk ID.
    pub id: String,
    /// Fused score (higher is more relevant).
    pub score: f32,
    /// Associated text content.
    pub text: String,
    /// Byte and line span if available.
    pub span_str: Option<String>,
}

/// Reciprocal Rank Fusion implementation.
///
/// Score formula: `RRF(d) = SUM_{m in M} (1.0 / (k + rank_m(d)))`
#[derive(Debug, Clone, Copy)]
pub struct ReciprocalRankFusion {
    /// Smoothing constant (standard default is 60).
    pub k: f64,
}

impl Default for ReciprocalRankFusion {
    fn default() -> Self {
        Self { k: 60.0 }
    }
}

impl ReciprocalRankFusion {
    /// Constructs a new [`ReciprocalRankFusion`] with custom smoothing constant `k`.
    #[must_use]
    pub const fn new(k: f64) -> Self {
        Self { k }
    }

    /// Combines multiple ranked candidate lists into a single deduplicated, re-scored list.
    #[must_use]
    pub fn fuse(&self, ranked_lists: &[Vec<SearchHit>]) -> Vec<SearchHit> {
        let mut score_map: HashMap<String, (f64, SearchHit)> = HashMap::new();

        for list in ranked_lists {
            for (rank_idx, hit) in list.iter().enumerate() {
                #[allow(clippy::cast_precision_loss)]
                let rank = (rank_idx + 1) as f64;
                let rrf_contribution = 1.0_f64 / (self.k + rank);

                score_map
                    .entry(hit.id.clone())
                    .and_modify(|(score, _)| *score += rrf_contribution)
                    .or_insert((rrf_contribution, hit.clone()));
            }
        }

        let mut fused: Vec<SearchHit> = score_map
            .into_iter()
            .map(|(_, (score, mut hit))| {
                #[allow(clippy::cast_possible_truncation)]
                let score_f32 = score as f32;
                hit.score = score_f32;
                hit
            })
            .collect();

        // Sort descending by fused score
        fused.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        fused
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rrf_disjoint_and_overlap() {
        let rrf = ReciprocalRankFusion::default();

        let hit1 = SearchHit {
            id: "doc-1".to_string(),
            score: 0.9,
            text: "first".to_string(),
            span_str: None,
        };
        let hit2 = SearchHit {
            id: "doc-2".to_string(),
            score: 0.8,
            text: "second".to_string(),
            span_str: None,
        };
        let hit3 = SearchHit {
            id: "doc-3".to_string(),
            score: 0.7,
            text: "third".to_string(),
            span_str: None,
        };

        // List A: doc-1 at rank 1, doc-2 at rank 2
        let list_a = vec![hit1.clone(), hit2.clone()];
        // List B: doc-2 at rank 1, doc-3 at rank 2
        let list_b = vec![hit2.clone(), hit3.clone()];

        let fused = rrf.fuse(&[list_a, list_b]);

        // doc-2 appears in both lists, so its combined score must be highest
        assert_eq!(fused[0].id, "doc-2");
        assert!(fused[0].score > fused[1].score);
    }
}
