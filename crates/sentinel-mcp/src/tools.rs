//! Tool registry and schema definitions for the MCP server.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// A tool definition exposed via MCP `list_tools`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    /// Unique tool name.
    pub name: String,
    /// Human-readable description.
    pub description: String,
    /// JSON Schema for the input parameters.
    pub parameters: Value,
}

/// Registry of all tools exposed by the MCP server.
pub struct ToolRegistry {
    tools: Vec<ToolDefinition>,
}

impl ToolRegistry {
    /// Builds the full built-in tool registry.
    #[must_use]
    pub fn new() -> Self {
        let tools = vec![
            ToolDefinition {
                name: "search".to_string(),
                description: "Hybrid dense+sparse retrieval over a tenant's document collection. Returns ranked chunks with citations.".to_string(),
                parameters: json!({
                    "type": "object",
                    "required": ["query", "tenant_id"],
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "Natural-language search query"
                        },
                        "tenant_id": {
                            "type": "string",
                            "description": "Tenant namespace to search within"
                        },
                        "k": {
                            "type": "integer",
                            "default": 5,
                            "description": "Maximum number of results to return"
                        }
                    }
                }),
            },
            ToolDefinition {
                name: "fetch_document".to_string(),
                description: "Fetch a single document's full text and metadata by ID.".to_string(),
                parameters: json!({
                    "type": "object",
                    "required": ["doc_id", "tenant_id"],
                    "properties": {
                        "doc_id": {
                            "type": "string",
                            "description": "Document UUID"
                        },
                        "tenant_id": {
                            "type": "string",
                            "description": "Owning tenant's namespace"
                        }
                    }
                }),
            },
            ToolDefinition {
                name: "ingest_text".to_string(),
                description: "On-the-fly ingestion of a text document into a tenant's collection.".to_string(),
                parameters: json!({
                    "type": "object",
                    "required": ["content", "tenant_id"],
                    "properties": {
                        "content": {
                            "type": "string",
                            "description": "Raw text content to ingest"
                        },
                        "tenant_id": {
                            "type": "string",
                            "description": "Target tenant namespace"
                        },
                        "source_name": {
                            "type": "string",
                            "description": "Optional human-readable source name"
                        }
                    }
                }),
            },
            ToolDefinition {
                name: "agent_search".to_string(),
                description: "Multi-hop agentic search: decomposes the query, iteratively retrieves evidence, judges sufficiency, and abstains when grounding is insufficient.".to_string(),
                parameters: json!({
                    "type": "object",
                    "required": ["query", "tenant_id"],
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "Complex query that may require multiple retrieval hops"
                        },
                        "tenant_id": {
                            "type": "string",
                            "description": "Tenant namespace"
                        },
                        "max_hops": {
                            "type": "integer",
                            "default": 5,
                            "description": "Maximum retrieval hops"
                        }
                    }
                }),
            },
        ];
        Self { tools }
    }

    /// Returns all tool definitions.
    #[must_use]
    pub fn list(&self) -> &[ToolDefinition] {
        &self.tools
    }

    /// Finds a tool definition by name.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&ToolDefinition> {
        self.tools.iter().find(|t| t.name == name)
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_has_all_tools() {
        let r = ToolRegistry::new();
        assert!(r.find("search").is_some());
        assert!(r.find("fetch_document").is_some());
        assert!(r.find("ingest_text").is_some());
        assert!(r.find("agent_search").is_some());
    }

    #[test]
    fn test_tool_params_are_valid_json_schema() {
        let r = ToolRegistry::new();
        for tool in r.list() {
            assert!(
                tool.parameters.get("type").is_some(),
                "tool {} missing type",
                tool.name
            );
        }
    }
}
