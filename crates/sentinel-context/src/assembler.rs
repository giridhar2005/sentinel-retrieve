//! Token-budgeted context assembler.
//!
//! Uses a greedy knapsack to select the highest-scoring evidence chunks
//! that fit within a token budget. Token count is approximated as
//! `ceil(char_count / 4)` — accurate enough for budget planning without
//! a full tokeniser dependency.

use sentinel_retrieval::fusion::SearchHit;

/// An assembled context window ready to be injected into an LLM prompt.
#[derive(Debug, Clone)]
pub struct AssembledContext {
    /// Ordered evidence chunks selected within the token budget.
    pub chunks: Vec<SearchHit>,
    /// Estimated total tokens consumed.
    pub tokens_used: usize,
    /// Token budget provided at assembly time.
    pub token_budget: usize,
    /// Whether any chunks were dropped due to budget exhaustion.
    pub truncated: bool,
}

impl AssembledContext {
    /// Renders the assembled context as a single string with chunk separators.
    #[must_use]
    pub fn render(&self) -> String {
        self.chunks
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let citation = h.span_str.as_deref().unwrap_or("n/a");
                format!("[{i}] ({citation})\n{}", h.text)
            })
            .collect::<Vec<_>>()
            .join("\n\n---\n\n")
    }
}

/// Assembles context from retrieved hits subject to a token budget.
pub struct ContextAssembler {
    /// Maximum tokens allowed in the assembled context.
    pub token_budget: usize,
}

impl ContextAssembler {
    /// Creates a new [`ContextAssembler`] with the given token budget.
    #[must_use]
    pub const fn new(token_budget: usize) -> Self {
        Self { token_budget }
    }

    /// Approximates token count for a string using the `chars / 4` heuristic.
    #[must_use]
    pub fn approx_tokens(text: &str) -> usize {
        text.chars().count().div_ceil(4)
    }

    /// Assembles an [`AssembledContext`] by greedily selecting hits in score order.
    #[must_use]
    pub fn assemble(&self, hits: &[SearchHit]) -> AssembledContext {
        // Sort descending by score (clone to avoid mutating caller's slice)
        let mut sorted: Vec<&SearchHit> = hits.iter().collect();
        sorted.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let mut selected: Vec<SearchHit> = Vec::new();
        let mut tokens_used = 0usize;
        let mut truncated = false;

        for hit in sorted {
            let cost = Self::approx_tokens(&hit.text);
            if tokens_used + cost <= self.token_budget {
                tokens_used += cost;
                selected.push(hit.clone());
            } else {
                truncated = true;
            }
        }

        AssembledContext {
            chunks: selected,
            tokens_used,
            token_budget: self.token_budget,
            truncated,
        }
    }
}

impl Default for ContextAssembler {
    fn default() -> Self {
        Self::new(4096)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(id: &str, text: &str, score: f32) -> SearchHit {
        SearchHit {
            id: id.to_string(),
            score,
            text: text.to_string(),
            span_str: None,
        }
    }

    #[test]
    fn test_assembler_respects_budget() {
        // 100-token budget; each "word " ≈ 1.25 tokens → need ~80 chars per chunk
        let assembler = ContextAssembler::new(10);
        let hits = vec![
            hit("a", "short text", 0.9),
            hit(
                "b",
                "this is a much longer text that will likely exceed the budget on its own",
                0.8,
            ),
        ];
        let ctx = assembler.assemble(&hits);
        assert!(ctx.tokens_used <= 10);
    }

    #[test]
    fn test_assembler_selects_by_score() {
        let assembler = ContextAssembler::new(1000);
        let hits = vec![
            hit("low", "low score result", 0.1),
            hit("high", "high score result", 0.9),
        ];
        let ctx = assembler.assemble(&hits);
        // High-score should be first
        assert_eq!(ctx.chunks[0].id, "high");
    }

    #[test]
    fn test_render_produces_separators() {
        let assembler = ContextAssembler::new(1000);
        let hits = vec![hit("a", "chunk one", 0.9), hit("b", "chunk two", 0.8)];
        let ctx = assembler.assemble(&hits);
        let rendered = ctx.render();
        assert!(rendered.contains("---"));
        assert!(rendered.contains("chunk one"));
    }
}
