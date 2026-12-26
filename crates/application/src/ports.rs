use async_trait::async_trait;
use uuid::Uuid;

use nukar_domain::organization::Organization;

/// Repository port: implemented in infrastructure (Postgres + SQLx).
#[async_trait]
pub trait OrganizationRepository: Send + Sync {
    async fn create(
        &self,
        org: &Organization,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<Organization>, Box<dyn std::error::Error + Send + Sync>>;
}

/// Authorization port: effective-access snapshot (permissions, scopes, active Organization)
/// resolved into JWT claims at login/refresh/switch (ADR 0004 — Rust port of ed-iam behaviour).
#[async_trait]
pub trait AuthorizationService: Send + Sync {
    async fn resolve_effective_access(
        &self,
        user_id: Uuid,
        active_organization_id: Option<Uuid>,
    ) -> Result<EffectiveAccess, Box<dyn std::error::Error + Send + Sync>>;
}

/// The effective-access snapshot carried in short-lived JWT claims.
#[derive(Debug, Clone)]
pub struct EffectiveAccess {
    pub user_id: Uuid,
    pub active_organization_id: Option<Uuid>,
    pub accessible_scope_ids: Vec<Uuid>,
    pub permissions: Vec<String>,
}
