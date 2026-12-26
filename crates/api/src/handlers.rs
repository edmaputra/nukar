use std::sync::Arc;

use axum::extract::{Extension, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nukar_application::auth::{self, AuthSession, LoginCommand};
use nukar_application::ports::{EffectiveAccess, ScopeSnapshot, ScopedContext};

use crate::error::ApiError;
use crate::state::AppState;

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
