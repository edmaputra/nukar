use nukar_common::AppError;

use crate::ports::EffectiveAccess;

/// Platform Operator permission set (no Organization or Store scope).
pub const PLATFORM_PERMISSIONS: &[&str] = &[
    "platform:organization:manage",
    "platform:organization:read",
];

/// Check a permission against the verified EffectiveAccess claims.
pub fn require_permission(access: &EffectiveAccess, permission: &str) -> Result<(), AppError> {
    if access.permissions.iter().any(|granted| granted == permission) {
        Ok(())
    } else {
        Err(AppError::Forbidden(format!(
            "missing permission: {permission}"
        )))
    }
}
