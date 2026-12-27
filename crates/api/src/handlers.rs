use std::sync::Arc;

use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nukar_application::auth::{self, AuthSession, LoginCommand};
use nukar_application::authorization::require_permission;
use nukar_application::onboarding::{self, OnboardOrganizationCommand};
use nukar_application::ports::{
    EffectiveAccess, OrganizationProfile, ScopeSnapshot, ScopedContext,
};

use crate::error::ApiError;
use crate::state::AppState;

const PERMISSION_PLATFORM_MANAGE: &str = "platform:organization:manage";
const PERMISSION_PLATFORM_READ: &str = "platform:organization:read";

/// Liveness check: the server is up and ready to serve requests.
pub async fn health() -> &'static str {
    "ok"
}

#[derive(Debug, Deserialize)]
pub struct LoginPayload {
    pub email: String,
    pub password: String,
    pub organization_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct SwitchOrganizationPayload {
    pub organization_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct MembershipDto {
    pub organization_id: Uuid,
    pub role: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponseDto {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: u64,
    pub active_organization_id: Option<Uuid>,
    pub organizations: Vec<MembershipDto>,
}

#[derive(Debug, Serialize)]
pub struct OrganizationDto {
    pub id: Uuid,
    pub name: String,
    pub currency: String,
    pub timezone: String,
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
pub struct MeResponse {
    pub user_id: Uuid,
    pub email: String,
    pub active_organization_id: Option<Uuid>,
    pub permissions: Vec<String>,
    pub scopes: Vec<ScopeSnapshot>,
    pub organization: Option<OrganizationDto>,
}

#[derive(Debug, Deserialize)]
pub struct OwnerPayload {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct StorePayload {
    pub name: String,
    pub currency: Option<String>,
    pub timezone: Option<String>,
    pub tax_rate_minor_units: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct OnboardOrganizationPayload {
    pub name: String,
    pub currency: Option<String>,
    pub timezone: Option<String>,
    pub owner: OwnerPayload,
    pub store: StorePayload,
}

#[derive(Debug, Serialize)]
pub struct OrganizationProfileDto {
    pub id: Uuid,
    pub name: String,
    pub currency: String,
    pub timezone: String,
    pub is_active: bool,
    pub store_count: i64,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct OnboardedOwnerDto {
    pub id: Uuid,
    pub email: String,
}

#[derive(Debug, Serialize)]
pub struct OnboardedStoreDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct OnboardOrganizationResponse {
    pub organization: OrganizationProfileDto,
    pub owner: OnboardedOwnerDto,
    pub store: OnboardedStoreDto,
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> Result<Json<AuthResponseDto>, ApiError> {
    let session = auth::login(
        state.identity.as_ref(),
        state.password_hasher.as_ref(),
        state.token_service.as_ref(),
        LoginCommand {
            email: payload.email,
            password: payload.password,
            organization_id: payload.organization_id,
        },
    )
    .await?;
    Ok(Json(auth_response(session)))
}

pub async fn switch_organization(
    State(state): State<AppState>,
    Extension(current): Extension<EffectiveAccess>,
    Json(payload): Json<SwitchOrganizationPayload>,
) -> Result<Json<AuthResponseDto>, ApiError> {
    let session = auth::switch_organization(
        state.identity.as_ref(),
        state.token_service.as_ref(),
        &current,
        payload.organization_id,
    )
    .await?;
    Ok(Json(auth_response(session)))
}

pub async fn me(
    Extension(access): Extension<EffectiveAccess>,
    Extension(context): Extension<Arc<dyn ScopedContext>>,
) -> Result<Json<MeResponse>, ApiError> {
    let organization = context
        .current_organization()
        .await?
        .map(|organization| OrganizationDto {
            id: organization.id,
            name: organization.name,
            currency: organization.currency,
            timezone: organization.timezone,
            is_active: organization.is_active,
        });

    Ok(Json(MeResponse {
        user_id: access.user_id,
        email: access.email.clone(),
        active_organization_id: access.active_organization_id,
        permissions: access.permissions.clone(),
        scopes: access
            .accessible_scopes
            .iter()
            .map(ScopeSnapshot::from)
            .collect(),
        organization,
    }))
}

/// Platform Operator onboarding: create an Organization with its first Owner
/// User and first Store atomically.
pub async fn create_organization(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Json(payload): Json<OnboardOrganizationPayload>,
) -> Result<(StatusCode, Json<OnboardOrganizationResponse>), ApiError> {
    require_permission(&access, PERMISSION_PLATFORM_MANAGE)?;

    let result = onboarding::onboard_organization(
        state.platform.as_ref(),
        state.password_hasher.as_ref(),
        OnboardOrganizationCommand {
            name: payload.name,
            currency: payload.currency,
            timezone: payload.timezone,
            owner_email: payload.owner.email,
            owner_password: payload.owner.password,
            store_name: payload.store.name,
            store_currency: payload.store.currency,
            store_timezone: payload.store.timezone,
            tax_rate_minor_units: payload.store.tax_rate_minor_units,
        },
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(OnboardOrganizationResponse {
            organization: profile_dto(result.organization),
            owner: OnboardedOwnerDto {
                id: result.owner_user_id,
                email: result.owner_email,
            },
            store: OnboardedStoreDto {
                id: result.store_id,
                name: result.store_name,
            },
        }),
    ))
}

/// Platform Operator views Organization profile metadata.
pub async fn get_organization_profile(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Path(organization_id): Path<Uuid>,
) -> Result<Json<OrganizationProfileDto>, ApiError> {
    require_permission(&access, PERMISSION_PLATFORM_READ)?;
    let profile =
        onboarding::find_organization_profile(state.platform.as_ref(), organization_id).await?;
    Ok(Json(profile_dto(profile)))
}

/// Platform Operator suspends an Organization.
pub async fn suspend_organization(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Path(organization_id): Path<Uuid>,
) -> Result<Json<OrganizationProfileDto>, ApiError> {
    require_permission(&access, PERMISSION_PLATFORM_MANAGE)?;
    let profile =
        onboarding::suspend_organization(state.platform.as_ref(), organization_id).await?;
    Ok(Json(profile_dto(profile)))
}

fn auth_response(session: AuthSession) -> AuthResponseDto {
    AuthResponseDto {
        access_token: session.token,
        token_type: "Bearer",
        expires_in: session.expires_in,
        active_organization_id: session.access.active_organization_id,
        organizations: session
            .organizations
            .into_iter()
            .map(|membership| MembershipDto {
                organization_id: membership.organization_id,
                role: membership.role.as_str().to_string(),
            })
            .collect(),
    }
}

fn profile_dto(profile: OrganizationProfile) -> OrganizationProfileDto {
    OrganizationProfileDto {
        id: profile.id,
        name: profile.name,
        currency: profile.currency,
        timezone: profile.timezone,
        is_active: profile.is_active,
        store_count: profile.store_count,
        created_at: profile.created_at,
    }
}
