//! Ephemeral multi-hop reasoning scratchpad.
//!
//! Stores intermediate reasoning steps and sub-query answers during a
//! multi-hop agentic loop. The scratchpad is in-memory only and is
//! discarded after each top-level query completes.

use std::collections::VecDeque;

/// A single reasoning step recorded during the agentic loop.
#[derive(Debug, Clone)]
pub struct ScratchpadEntry {
    /// The sub-query that produced this entry.
    pub sub_query: String,
    /// Hop index (0-based) at which this entry was added.
    pub hop: usize,
    /// Intermediate finding or synthesis note.
    pub finding: String,
}

/// Ephemeral multi-hop scratchpad bounded by entry count.
#[derive(Debug, Default)]
pub struct Scratchpad {
    entries: VecDeque<ScratchpadEntry>,
    max_entries: usize,
}

impl Scratchpad {
    /// Creates a new [`Scratchpad`] bounded by `max_entries`.
    #[must_use]
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: VecDeque::new(),
            max_entries,
        }
    }

    /// Appends a new entry, evicting the oldest if at capacity.
    pub fn push(&mut self, sub_query: impl Into<String>, hop: usize, finding: impl Into<String>) {
        if self.entries.len() >= self.max_entries {
            self.entries.pop_front();
        }
        self.entries.push_back(ScratchpadEntry {
            sub_query: sub_query.into(),
            hop,
            finding: finding.into(),
        });
    }

    /// Returns all entries in insertion order.
    #[must_use]
    pub fn entries(&self) -> &VecDeque<ScratchpadEntry> {
        &self.entries
    }

    /// Renders the scratchpad as a compact chain-of-thought string.
    #[must_use]
    pub fn render(&self) -> String {
        self.entries
            .iter()
            .map(|e| format!("[hop {}] Q: {} → {}", e.hop, e.sub_query, e.finding))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Clears all entries.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Returns the number of entries currently in the scratchpad.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if the scratchpad has no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_and_render() {
        let mut pad = Scratchpad::new(10);
        pad.push("What is RAG?", 0, "RAG combines retrieval with generation");
        pad.push("How does Qdrant work?", 1, "Qdrant stores dense vectors");
        let rendered = pad.render();
        assert!(rendered.contains("[hop 0]"));
        assert!(rendered.contains("[hop 1]"));
    }

    #[test]
    fn test_bounded_eviction() {
        let mut pad = Scratchpad::new(2);
        pad.push("q1", 0, "f1");
        pad.push("q2", 1, "f2");
        pad.push("q3", 2, "f3"); // should evict q1
        assert_eq!(pad.len(), 2);
        assert_eq!(pad.entries()[0].sub_query, "q2");
    }
}
