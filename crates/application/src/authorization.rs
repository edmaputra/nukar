use nukar_common::AppError;

use crate::ports::EffectiveAccess;

pub const PERMISSION_PLATFORM_MANAGE: &str = "platform:organization:manage";
pub const PERMISSION_PLATFORM_READ: &str = "platform:organization:read";
pub const PERMISSION_CATALOG_MANAGE: &str = "catalog:manage";
pub const PERMISSION_CATALOG_READ: &str = "catalog:read";
pub const PERMISSION_USER_MANAGE: &str = "user:manage";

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
}
