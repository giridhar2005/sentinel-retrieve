//! In-memory mock vector search engine for offline integration testing and CI environments.

use crate::fusion::SearchHit;
use sentinel_core::types::TenantId;
use sentinel_index::simd::cosine_similarity;
use std::collections::HashMap;

/// An indexed mock point in memory.
#[derive(Debug, Clone)]
pub struct MockPoint {
    /// Unique point identifier.
    pub id: String,
    /// Tenant ownership identifier.
    pub tenant: TenantId,
    /// Dense float embedding vector.
    pub vector: Vec<f32>,
    /// Underlying chunk text content.
    pub text: String,
    /// Optional source byte and line span string.
    pub span: Option<String>,
}

/// Zero-dependency mock index providing exact cosine KNN search.
#[derive(Debug, Default)]
pub struct MockVectorEngine {
    points: HashMap<String, MockPoint>,
}

impl MockVectorEngine {
    /// Creates a new empty [`MockVectorEngine`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            points: HashMap::new(),
        }
    }

    /// Upserts a point into the mock engine.
    pub fn upsert(&mut self, point: MockPoint) {
        self.points.insert(point.id.clone(), point);
    }

    /// Performs exact cosine similarity search filtered strictly by tenant.
    #[must_use]
    pub fn search(&self, tenant: &TenantId, query_vec: &[f32], top_k: usize) -> Vec<SearchHit> {
        let mut scored: Vec<(f32, &MockPoint)> = self
            .points
            .values()
            .filter(|p| p.tenant == *tenant)
            .map(|p| {
                let score = cosine_similarity(query_vec, &p.vector);
                (score, p)
            })
            .collect();

        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        scored
            .into_iter()
            .take(top_k)
            .map(|(score, point)| SearchHit {
                id: point.id.clone(),
                score,
                text: point.text.clone(),
                span_str: point.span.clone(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_vector_engine_tenant_isolation() {
        let mut engine = MockVectorEngine::new();
        let tenant_a = TenantId::new("tenant-a").expect("valid");
        let tenant_b = TenantId::new("tenant-b").expect("valid");

        engine.upsert(MockPoint {
            id: "p1".to_string(),
            tenant: tenant_a.clone(),
            vector: vec![1.0, 0.0, 0.0],
            text: "Confidential Tenant A Document".to_string(),
            span: Some("1-10".to_string()),
        });

        engine.upsert(MockPoint {
            id: "p2".to_string(),
            tenant: tenant_b.clone(),
            vector: vec![1.0, 0.0, 0.0],
            text: "Confidential Tenant B Document".to_string(),
            span: Some("1-10".to_string()),
        });

        let results_a = engine.search(&tenant_a, &[1.0, 0.0, 0.0], 5);
        assert_eq!(results_a.len(), 1);
        assert_eq!(results_a[0].id, "p1");

        let results_b = engine.search(&tenant_b, &[1.0, 0.0, 0.0], 5);
        assert_eq!(results_b.len(), 1);
        assert_eq!(results_b[0].id, "p2");
    }
}
