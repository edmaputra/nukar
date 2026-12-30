use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nukar_common::AppError;
use nukar_domain::catalog::{Category, Modifier, ModifierGroup, Product, Variant};
use nukar_domain::membership::Membership;
use nukar_domain::organization::Organization;
use nukar_domain::scope::Scope;
use nukar_domain::shift::Shift;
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

/// Password hashing/verification port (bcrypt adapter in infrastructure).
pub trait PasswordHasher: Send + Sync {
    fn hash(&self, password: &str) -> Result<String, AppError>;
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

/// Metadata view of an Organization for the Platform Operator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrganizationProfile {
    pub id: Uuid,
    pub name: String,
    pub currency: String,
    pub timezone: String,
    pub is_active: bool,
    pub store_count: i64,
    pub created_at: String,
}

/// Data required to onboard an Organization with its first Owner and first Store.
#[derive(Debug, Clone)]
pub struct OrganizationOnboarding {
    pub organization_id: Uuid,
    pub name: String,
    pub currency: String,
    pub timezone: String,
    pub owner_user_id: Uuid,
    pub owner_email: String,
    pub owner_password_hash: String,
    pub store_id: Uuid,
    pub store_name: String,
    pub store_currency: String,
    pub store_timezone: String,
    pub tax_rate_minor_units: i64,
}

#[derive(Debug, Clone)]
pub struct OnboardedOrganization {
    pub profile: OrganizationProfile,
    pub owner_user_id: Uuid,
}

/// Platform Operator operations on Organization metadata. Implemented with the
/// least-privilege `nukar_platform` DB role (no grants on sales tables).
#[async_trait]
pub trait PlatformRepository: Send + Sync {
    async fn create_organization_with_owner_and_store(
        &self,
        onboarding: &OrganizationOnboarding,
    ) -> Result<OnboardedOrganization, AppError>;
    async fn find_organization_profile(
        &self,
        organization_id: Uuid,
    ) -> Result<Option<OrganizationProfile>, AppError>;
    async fn suspend_organization(
        &self,
        organization_id: Uuid,
    ) -> Result<Option<OrganizationProfile>, AppError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModifierGroupDetail {
    pub group: ModifierGroup,
    pub modifiers: Vec<Modifier>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductDetail {
    pub product: Product,
    pub variants: Vec<Variant>,
    pub modifier_groups: Vec<ModifierGroupDetail>,
}

/// Catalog persistence port. Every method runs under the request Organization's
/// RLS context; organization_id must come from the verified JWT claim.
#[async_trait]
pub trait CatalogRepository: Send + Sync {
    async fn create_category(
        &self,
        organization_id: Uuid,
        category: &Category,
    ) -> Result<(), AppError>;
    async fn list_categories(&self, organization_id: Uuid) -> Result<Vec<Category>, AppError>;
    async fn find_category(
        &self,
        organization_id: Uuid,
        category_id: Uuid,
    ) -> Result<Option<Category>, AppError>;
    async fn create_product_detail(
        &self,
        organization_id: Uuid,
        detail: &ProductDetail,
    ) -> Result<(), AppError>;
    async fn find_product_detail(
        &self,
        organization_id: Uuid,
        product_id: Uuid,
    ) -> Result<Option<ProductDetail>, AppError>;
    async fn list_products(&self, organization_id: Uuid) -> Result<Vec<Product>, AppError>;
    async fn add_variant(
        &self,
        organization_id: Uuid,
        variant: &Variant,
    ) -> Result<(), AppError>;
    async fn deactivate_product(
        &self,
        organization_id: Uuid,
        product_id: Uuid,
    ) -> Result<Option<Product>, AppError>;
    async fn deactivate_variant(
        &self,
        organization_id: Uuid,
        variant_id: Uuid,
    ) -> Result<Option<Variant>, AppError>;
    async fn add_modifier_group(
        &self,
        organization_id: Uuid,
        group: &ModifierGroup,
        modifiers: &[Modifier],
    ) -> Result<(), AppError>;
    async fn find_modifier_group(
        &self,
        organization_id: Uuid,
        group_id: Uuid,
    ) -> Result<Option<ModifierGroup>, AppError>;
    async fn add_modifier(
        &self,
        organization_id: Uuid,
        modifier: &Modifier,
    ) -> Result<(), AppError>;
    async fn delete_product(
        &self,
        organization_id: Uuid,
        product_id: Uuid,
    ) -> Result<bool, AppError>;
    async fn delete_variant(
        &self,
        organization_id: Uuid,
        variant_id: Uuid,
    ) -> Result<bool, AppError>;
}

/// Data required for an Owner to create a Cashier Membership with Store scopes.
#[derive(Debug, Clone)]
pub struct NewCashierMembership {
    pub email: String,
    pub password_hash: Option<String>,
    pub store_ids: Vec<Uuid>,
}

#[derive(Debug, Clone)]
pub struct CreatedCashierMembership {
    pub user_id: Uuid,
    pub email: String,
    pub membership_id: Uuid,
    pub store_ids: Vec<Uuid>,
    pub user_created: bool,
}

/// Owner-scoped Cashier provisioning port.
#[async_trait]
pub trait MembershipRepository: Send + Sync {
    async fn create_cashier_membership(
        &self,
        organization_id: Uuid,
        membership: &NewCashierMembership,
    ) -> Result<CreatedCashierMembership, AppError>;
}

/// Shift persistence port. All methods run under the request Organization's
/// RLS context; organization_id comes from the verified JWT claim.
#[async_trait]
pub trait ShiftRepository: Send + Sync {
    async fn create_open_shift(
        &self,
        organization_id: Uuid,
        shift: &Shift,
    ) -> Result<Shift, AppError>;
    async fn find_open_shift(
        &self,
        organization_id: Uuid,
        store_id: Uuid,
        cashier_user_id: Uuid,
    ) -> Result<Option<Shift>, AppError>;
    async fn find_open_shift_by_id(
        &self,
        organization_id: Uuid,
        shift_id: Uuid,
    ) -> Result<Option<Shift>, AppError>;
    async fn close_shift(
        &self,
        organization_id: Uuid,
        shift_id: Uuid,
        cashier_user_id: Uuid,
        counted_cash_minor_units: i64,
        expected_cash_minor_units: i64,
        variance_minor_units: i64,
    ) -> Result<Option<Shift>, AppError>;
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
