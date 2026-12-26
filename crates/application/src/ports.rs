use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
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
}

/// A User together with their stored credential hash, returned only by the
/// authentication path.
#[derive(Debug, Clone)]
pub struct UserCredentials {
    pub user: User,
    pub password_hash: String,
}

/// Identity data needed to authenticate and resolve EffectiveAccess.
/// Implemented in infrastructure (Postgres + SQLx) under the non-owner app role.
#[async_trait]
pub trait IdentityRepository: Send + Sync {
    async fn find_user_by_email(&self, email: &str) -> Result<Option<UserCredentials>, AppError>;
    async fn find_user_by_id(&self, user_id: Uuid) -> Result<Option<User>, AppError>;
    async fn list_memberships_for_user(&self, user_id: Uuid) -> Result<Vec<Membership>, AppError>;
    async fn list_store_scopes(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
        membership_id: Uuid,
    ) -> Result<Vec<Uuid>, AppError>;
    async fn is_organization_active(&self, organization_id: Uuid) -> Result<bool, AppError>;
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

/// Request-scoped RLS context established by middleware from the verified JWT
/// claim. Repositories/handlers use this context instead of accepting a
/// client-supplied Organization id.
#[async_trait]
pub trait ScopedContext: Send + Sync {
    async fn current_organization(&self) -> Result<Option<Organization>, AppError>;
    /// End the request transaction and return the connection to the pool clean.
    async fn finish(&self) -> Result<(), AppError>;
}

/// Creates a request-scoped RLS transaction switched to the non-owner app role.
#[async_trait]
pub trait RlsContextFactory: Send + Sync {
    async fn begin(
        &self,
        organization_id: Option<Uuid>,
    ) -> Result<Arc<dyn ScopedContext>, AppError>;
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

/// Single wire shape for a Scope in JWT claims and API responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeSnapshot {
    #[serde(rename = "type")]
    pub kind: String,
    pub organization_id: Option<Uuid>,
    pub store_id: Option<Uuid>,
}

impl From<&Scope> for ScopeSnapshot {
    fn from(scope: &Scope) -> Self {
        match scope {
            Scope::Organization { organization_id } => Self {
                kind: "organization".to_string(),
                organization_id: Some(*organization_id),
                store_id: None,
            },
            Scope::Store {
                organization_id,
                store_id,
            } => Self {
                kind: "store".to_string(),
                organization_id: Some(*organization_id),
                store_id: Some(*store_id),
            },
            Scope::Platform => Self {
                kind: "platform".to_string(),
                organization_id: None,
                store_id: None,
            },
        }
    }
}

impl TryFrom<ScopeSnapshot> for Scope {
    type Error = AppError;

    fn try_from(snapshot: ScopeSnapshot) -> Result<Self, Self::Error> {
        match snapshot.kind.as_str() {
            "organization" => snapshot
                .organization_id
                .map(Scope::organization)
                .ok_or_else(|| AppError::Unauthorized("invalid organization scope".into())),
            "store" => match (snapshot.organization_id, snapshot.store_id) {
                (Some(organization_id), Some(store_id)) => {
                    Ok(Scope::store(organization_id, store_id))
                }
                _ => Err(AppError::Unauthorized("invalid store scope".into())),
            },
            "platform" => Ok(Scope::Platform),
            _ => Err(AppError::Unauthorized("unknown scope type".into())),
        }
    }
}
