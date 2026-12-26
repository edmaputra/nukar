use async_trait::async_trait;
use uuid::Uuid;

use nukar_common::AppError;
use nukar_domain::membership::Membership;
use nukar_domain::organization::Organization;
use nukar_domain::scope::Scope;
use nukar_domain::user::User;

/// Repository port: implemented in infrastructure (Postgres + SQLx).
#[async_trait]
pub trait OrganizationRepository: Send + Sync {
    async fn create(&self, org: &Organization) -> Result<(), AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Organization>, AppError>;
}

/// A User together with their stored credential hash, returned only by the
/// authentication path.
#[derive(Debug, Clone)]
pub struct UserCredentials {
    pub user: User,
    pub password_hash: String,
}

/// Identity data needed to authenticate and resolve EffectiveAccess.
/// Implemented in infrastructure (Postgres + SQLx).
#[async_trait]
pub trait IdentityRepository: Send + Sync {
    async fn find_user_by_email(&self, email: &str) -> Result<Option<UserCredentials>, AppError>;
    async fn find_user_by_id(&self, user_id: Uuid) -> Result<Option<User>, AppError>;
    async fn list_memberships_for_user(&self, user_id: Uuid) -> Result<Vec<Membership>, AppError>;
    async fn list_store_scopes(
        &self,
        organization_id: Uuid,
        membership_id: Uuid,
    ) -> Result<Vec<Uuid>, AppError>;
}

/// Password verification port (bcrypt adapter in infrastructure).
pub trait PasswordHasher: Send + Sync {
    fn verify(&self, password: &str, hash: &str) -> bool;
}

/// JWT issuing/verification port (HMAC-SHA256 adapter in infrastructure).
pub trait TokenService: Send + Sync {
    fn issue(&self, access: &EffectiveAccess) -> Result<String, AppError>;
    fn verify(&self, token: &str) -> Result<EffectiveAccess, AppError>;
    fn ttl_seconds(&self) -> u64;
}

/// The effective-access snapshot carried in short-lived JWT claims
/// (ADR 0004 — Rust port of ed-iam behaviour).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveAccess {
    pub user_id: Uuid,
    pub email: String,
    pub active_organization_id: Option<Uuid>,
    pub accessible_scopes: Vec<Scope>,
    pub permissions: Vec<String>,
}
