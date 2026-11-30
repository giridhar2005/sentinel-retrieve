//! Tenant-based access control guard.
//!
//! Enforces that query tenant IDs match the payload `tenant_id` stored on each
//! retrieved chunk. This prevents cross-tenant data leakage even if the vector
//! search returns a result from the wrong namespace.

use sentinel_core::TenantId;

use crate::error::{GuardError, GuardResult};

/// Validates tenant isolation invariants for search results.
#[derive(Debug, Clone)]
pub struct TenantGuard;

impl TenantGuard {
    /// Verifies that `result_tenant` matches the `requester` tenant.
    ///
    /// # Errors
    /// Returns [`GuardError::AccessDenied`] if tenants do not match.
    pub fn check_access(
        &self,
        requester: &TenantId,
        result_tenant: &str,
        resource_id: &str,
    ) -> GuardResult<()> {
        if requester.as_str() == result_tenant {
            Ok(())
        } else {
            Err(GuardError::AccessDenied {
                tenant: requester.as_str().to_string(),
                resource: resource_id.to_string(),
            })
        }
    }

    /// Filters a list of `(resource_id, tenant_id)` pairs, returning only those
    /// accessible by `requester`. Logs each violation at WARN level.
    #[must_use]
    pub fn filter_accessible<'a>(
        &self,
        requester: &TenantId,
        items: &'a [(String, String)],
    ) -> Vec<&'a (String, String)> {
        items
            .iter()
            .filter(|(resource_id, tenant_id)| {
                let ok = self.check_access(requester, tenant_id, resource_id).is_ok();
                if !ok {
                    tracing::warn!(
                        requester = requester.as_str(),
                        resource = resource_id,
                        result_tenant = tenant_id,
                        "ACL violation: cross-tenant result stripped"
                    );
                }
                ok
            })
            .collect()
    }
}

impl Default for TenantGuard {
    fn default() -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tenant(s: &str) -> TenantId {
        TenantId::new(s).expect("valid tenant id")
    }

    #[test]
    fn test_same_tenant_allowed() {
        let guard = TenantGuard;
        assert!(guard.check_access(&tenant("acme"), "acme", "doc-1").is_ok());
    }

    #[test]
    fn test_cross_tenant_denied() {
        let guard = TenantGuard;
        let err = guard.check_access(&tenant("acme"), "rival", "doc-secret");
        assert!(err.is_err());
        let msg = err.unwrap_err().to_string();
        assert!(msg.contains("doc-secret"));
    }

    #[test]
    fn test_filter_strips_cross_tenant() {
        let guard = TenantGuard;
        let items = vec![
            ("doc-1".to_string(), "acme".to_string()),
            ("doc-2".to_string(), "rival".to_string()),
            ("doc-3".to_string(), "acme".to_string()),
        ];
        let accessible = guard.filter_accessible(&tenant("acme"), &items);
        assert_eq!(accessible.len(), 2);
        assert!(accessible.iter().all(|(_, t)| t == "acme"));
    }
}
