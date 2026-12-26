use uuid::Uuid;

use nukar_common::AppError;
use nukar_domain::membership::{Membership, Role};
use nukar_domain::scope::Scope;
use nukar_domain::user::User;

use crate::ports::{EffectiveAccess, IdentityRepository, PasswordHasher, TokenService};

/// Platform Operator permissions (no Organization or Store scope).
pub const PLATFORM_PERMISSIONS: &[&str] = &[
    "platform:organization:manage",
    "platform:organization:read",
];

#[derive(Debug, Clone)]
pub struct LoginCommand {
    pub email: String,
    pub password: String,
    pub organization_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MembershipSummary {
    pub organization_id: Uuid,
    pub role: Role,
}

#[derive(Debug, Clone)]
pub struct AuthSession {
    pub access: EffectiveAccess,
    pub token: String,
    pub expires_in: u64,
    pub organizations: Vec<MembershipSummary>,
}

/// Sign in with email and password; resolve the EffectiveAccess snapshot for the
/// chosen (or default) active Organization and encode it in a JWT.
pub async fn login(
    identity: &dyn IdentityRepository,
    hasher: &dyn PasswordHasher,
    tokens: &dyn TokenService,
    command: LoginCommand,
) -> Result<AuthSession, AppError> {
    let email = command.email.trim().to_lowercase();
    let credentials = identity
        .find_user_by_email(&email)
        .await?
        .ok_or_else(|| AppError::Unauthorized("invalid email or password".into()))?;

    if !hasher.verify(&command.password, &credentials.password_hash) {
        return Err(AppError::Unauthorized("invalid email or password".into()));
    }

    let memberships = identity
        .list_memberships_for_user(credentials.user.id)
        .await?;

    let active_membership = match command.organization_id {
        Some(organization_id) => {
            let membership = memberships
                .iter()
                .find(|membership| membership.organization_id == organization_id)
                .cloned()
                .ok_or_else(|| {
                    AppError::Forbidden("not a member of the requested organization".into())
                })?;
            ensure_organization_active(identity, organization_id).await?;
            Some(membership)
        }
        None => {
            let mut selected = None;
            for membership in &memberships {
                if identity
                    .is_organization_active(membership.organization_id)
                    .await?
                {
                    selected = Some(membership.clone());
                    break;
                }
            }
            selected
        }
    };

    if active_membership.is_none()
        && !credentials.user.is_platform_operator
        && !memberships.is_empty()
    {
        return Err(AppError::Forbidden(
            "organization is suspended".into(),
        ));
    }

    issue_session(
        identity,
        tokens,
        &credentials.user,
        active_membership.as_ref(),
        &memberships,
    )
    .await
}

/// Switch the active Organization for this session: verify membership, resolve
/// a fresh EffectiveAccess snapshot and issue a new JWT.
pub async fn switch_organization(
    identity: &dyn IdentityRepository,
    tokens: &dyn TokenService,
    current: &EffectiveAccess,
    target_organization_id: Uuid,
) -> Result<AuthSession, AppError> {
    let user = identity
        .find_user_by_id(current.user_id)
        .await?
        .ok_or_else(|| AppError::Unauthorized("user no longer exists".into()))?;

    let memberships = identity.list_memberships_for_user(user.id).await?;
    let membership = memberships
        .iter()
        .find(|membership| membership.organization_id == target_organization_id)
        .cloned()
        .ok_or_else(|| {
            AppError::Forbidden("not a member of the target organization".into())
        })?;

    ensure_organization_active(identity, target_organization_id).await?;

    issue_session(identity, tokens, &user, Some(&membership), &memberships).await
}

/// Build the EffectiveAccess snapshot for a User in an active Membership (or
/// platform-wide for a Platform Operator with no active Organization).
pub async fn resolve_effective_access(
    identity: &dyn IdentityRepository,
    user: &User,
    active_membership: Option<&Membership>,
) -> Result<EffectiveAccess, AppError> {
    if let Some(membership) = active_membership {
        let permissions = membership
            .role
            .permissions()
            .iter()
            .map(|permission| permission.to_string())
            .collect();
        let accessible_scopes = match membership.role {
            Role::Owner => vec![Scope::organization(membership.organization_id)],
            Role::Cashier => identity
                .list_store_scopes(
                    user.id,
                    membership.organization_id,
                    membership.id,
                )
                .await?
                .into_iter()
                .map(|store_id| Scope::store(membership.organization_id, store_id))
                .collect(),
        };
        return Ok(EffectiveAccess {
            user_id: user.id,
            email: user.email.clone(),
            active_organization_id: Some(membership.organization_id),
            accessible_scopes,
            permissions,
        });
    }

    if user.is_platform_operator {
        return Ok(EffectiveAccess {
            user_id: user.id,
            email: user.email.clone(),
            active_organization_id: None,
            accessible_scopes: Vec::new(),
            permissions: PLATFORM_PERMISSIONS
                .iter()
                .map(|permission| permission.to_string())
                .collect(),
        });
    }

    Err(AppError::Forbidden(
        "user has no organization membership".into(),
    ))
}

async fn ensure_organization_active(
    identity: &dyn IdentityRepository,
    organization_id: Uuid,
) -> Result<(), AppError> {
    if identity.is_organization_active(organization_id).await? {
        Ok(())
    } else {
        Err(AppError::Forbidden("organization is suspended".into()))
    }
}

async fn issue_session(
    identity: &dyn IdentityRepository,
    tokens: &dyn TokenService,
    user: &User,
    active_membership: Option<&Membership>,
    memberships: &[Membership],
) -> Result<AuthSession, AppError> {
    let access = resolve_effective_access(identity, user, active_membership).await?;
    let token = tokens.issue(&access)?;
    Ok(AuthSession {
        access,
        token,
        expires_in: tokens.ttl_seconds(),
        organizations: summarize_memberships(memberships),
    })
}

fn summarize_memberships(memberships: &[Membership]) -> Vec<MembershipSummary> {
    memberships
        .iter()
        .map(|membership| MembershipSummary {
            organization_id: membership.organization_id,
            role: membership.role,
        })
        .collect()
}
