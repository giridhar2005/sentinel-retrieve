//! Static prefix builder for LLM cache-friendly prompts.
//!
//! Always prepends the system prompt and collection schema before any
//! retrieved evidence. This maximises prefix cache hits on hosted LLMs
//! (Anthropic prompt caching, `OpenAI` prefix matching, etc.).

/// Builds the static prefix portion of an LLM prompt.
pub struct PrefixBuilder {
    system_prompt: String,
    collection_schema: Option<String>,
}

impl PrefixBuilder {
    /// Creates a new [`PrefixBuilder`] with the given system prompt.
    #[must_use]
    pub fn new(system_prompt: impl Into<String>) -> Self {
        Self {
            system_prompt: system_prompt.into(),
            collection_schema: None,
        }
    }

    /// Attaches an optional collection schema description to the prefix.
    #[must_use]
    pub fn with_schema(mut self, schema: impl Into<String>) -> Self {
        self.collection_schema = Some(schema.into());
        self
    }

    /// Renders the full static prefix string.
    ///
    /// Order: system prompt → schema (if any) → separator.
    #[must_use]
    pub fn render(&self) -> String {
        let mut parts = vec![self.system_prompt.clone()];
        if let Some(schema) = &self.collection_schema {
            parts.push(format!("## Collection Schema\n{schema}"));
        }
        parts.push("## Retrieved Evidence".to_string());
        parts.join("\n\n")
    }

    /// Returns the estimated token cost of the prefix.
    #[must_use]
    pub fn token_cost(&self) -> usize {
        self.render().chars().count().div_ceil(4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prefix_contains_system_prompt() {
        let prefix = PrefixBuilder::new("You are a helpful RAG assistant.").render();
        assert!(prefix.contains("You are a helpful RAG assistant."));
        assert!(prefix.contains("Retrieved Evidence"));
    }

    #[test]
    fn test_prefix_with_schema() {
        let prefix = PrefixBuilder::new("System prompt")
            .with_schema("fields: title, body, tenant_id")
            .render();
        assert!(prefix.contains("Collection Schema"));
        assert!(prefix.contains("tenant_id"));
    }
}
