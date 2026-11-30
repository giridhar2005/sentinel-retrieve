//! Dynamic tool retrieval index.
//!
//! Indexes MCP tool descriptions and retrieves the top-k most relevant tools for
//! a given task description, reducing prompt token bloat by injecting only the
//! tools an agent actually needs.

use crate::tools::ToolDefinition;

/// In-memory semantic-ish tool index using token overlap scoring.
#[derive(Debug, Clone)]
pub struct ToolIndex {
    tools: Vec<ToolDefinition>,
}

impl ToolIndex {
    /// Builds an index from a tool registry's definitions.
    #[must_use]
    pub fn new(tools: Vec<ToolDefinition>) -> Self {
        Self { tools }
    }

    /// Retrieves the top-`k` tools most relevant to `task`.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn retrieve(&self, task: &str, k: usize) -> Vec<ToolDefinition> {
        let task_tokens: std::collections::HashSet<String> = task
            .to_lowercase()
            .split_whitespace()
            .map(str::to_string)
            .collect();

        let mut scored: Vec<(f32, &ToolDefinition)> = self
            .tools
            .iter()
            .map(|t| {
                let hay = format!("{} {}", t.name, t.description).to_lowercase();
                let hay_tokens: std::collections::HashSet<String> =
                    hay.split_whitespace().map(str::to_string).collect();
                let overlap = task_tokens.intersection(&hay_tokens).count() as f32;
                let score = if task_tokens.is_empty() {
                    0.0
                } else {
                    overlap / task_tokens.len() as f32
                };
                (score, t)
            })
            .collect();

        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        scored.into_iter().take(k).map(|(_, t)| t.clone()).collect()
    }

    /// Estimated token savings vs injecting the full catalog.
    ///
    /// Returns `(full_tokens, retrieved_tokens)` approximate counts (4 chars/token).
    #[must_use]
    pub fn token_savings(&self, task: &str, k: usize) -> (usize, usize) {
        let full = self
            .tools
            .iter()
            .map(|t| (t.name.len() + t.description.len()) / 4)
            .sum();
        let retrieved = self
            .retrieve(task, k)
            .iter()
            .map(|t| (t.name.len() + t.description.len()) / 4)
            .sum();
        (full, retrieved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::ToolRegistry;

    #[test]
    fn test_retrieve_returns_k() {
        let reg = ToolRegistry::new();
        let idx = ToolIndex::new(reg.list().to_vec());
        let res = idx.retrieve("search documents", 2);
        assert_eq!(res.len(), 2);
    }

    #[test]
    fn test_token_savings_positive() {
        let reg = ToolRegistry::new();
        let idx = ToolIndex::new(reg.list().to_vec());
        let (full, retr) = idx.token_savings("search documents", 1);
        assert!(retr < full);
    }
}
