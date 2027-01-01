use nukar_common::AppError;
use nukar_domain::scope::Scope;
use uuid::Uuid;

use crate::ports::EffectiveAccess;

pub const PERMISSION_PLATFORM_MANAGE: &str = "platform:organization:manage";
pub const PERMISSION_PLATFORM_READ: &str = "platform:organization:read";
pub const PERMISSION_CATALOG_MANAGE: &str = "catalog:manage";
pub const PERMISSION_CATALOG_READ: &str = "catalog:read";
pub const PERMISSION_USER_MANAGE: &str = "user:manage";
pub const PERMISSION_SHIFT_OPEN: &str = "shift:open";
pub const PERMISSION_SHIFT_CLOSE: &str = "shift:close";

/// Platform Operator permission set (no Organization or Store scope).
pub const PLATFORM_PERMISSIONS: &[&str] = &[PERMISSION_PLATFORM_MANAGE, PERMISSION_PLATFORM_READ];

impl EffectiveAccess {
    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.iter().any(|granted| granted == permission)
    }

    pub fn require_permission(&self, permission: &str) -> Result<(), AppError> {
        if self.has_permission(permission) {
            Ok(())
        } else {
            Err(AppError::Forbidden(format!(
                "missing permission: {permission}"
            )))
        }
    }

    /// Owner (Organization scope) can access every Store in the Organization;
    /// Cashier only the Store scopes assigned to them.
    pub fn can_access_store(&self, organization_id: Uuid, store_id: Uuid) -> bool {
        self.accessible_scopes.iter().any(|scope| match scope {
            Scope::Organization {
                organization_id: org,
            } => *org == organization_id,
            Scope::Store {
                organization_id: org,
                store_id: scoped_store,
            } => *org == organization_id && *scoped_store == store_id,
            Scope::Platform => false,
        })
    }

    pub fn require_store_access(
        &self,
        organization_id: Uuid,
        store_id: Uuid,
    ) -> Result<(), AppError> {
        if self.can_access_store(organization_id, store_id) {
            Ok(())
        } else {
            Err(AppError::Forbidden("store is not in your scope".into()))
        }
    }
}
