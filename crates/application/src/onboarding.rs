use uuid::Uuid;

use nukar_common::AppError;

use crate::normalize_email;
use crate::ports::{
    OrganizationOnboarding, OrganizationProfile, PasswordHasher, PlatformRepository,
};

#[derive(Debug, Clone)]
pub struct OnboardOrganizationCommand {
    pub name: String,
    pub currency: Option<String>,
    pub timezone: Option<String>,
    pub owner_email: String,
    pub owner_password: String,
    pub store_name: String,
    pub store_currency: Option<String>,
    pub store_timezone: Option<String>,
    pub tax_rate_minor_units: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct OnboardOrganizationResult {
    pub organization: OrganizationProfile,
    pub owner_user_id: Uuid,
    pub owner_email: String,
    pub store_id: Uuid,
    pub store_name: String,
}

/// Onboard a merchant: create the Organization, its first Owner User, and its
/// first Store atomically.
pub async fn onboard_organization(
    platform: &dyn PlatformRepository,
    hasher: &dyn PasswordHasher,
    command: OnboardOrganizationCommand,
) -> Result<OnboardOrganizationResult, AppError> {
    let name = command.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::BadRequest("organization name is required".into()));
    }

    let store_name = command.store_name.trim().to_string();
    if store_name.is_empty() {
        return Err(AppError::BadRequest("store name is required".into()));
    }

    let owner_email = normalize_email(&command.owner_email);
    if owner_email.is_empty() || !owner_email.contains('@') {
        return Err(AppError::BadRequest("valid owner email is required".into()));
    }

    if command.owner_password.len() < 8 {
        return Err(AppError::BadRequest(
            "owner password must be at least 8 characters".into(),
        ));
    }

    let currency = command
        .currency
        .unwrap_or_else(|| "IDR".to_string());
    if !currency.eq_ignore_ascii_case("IDR") {
        return Err(AppError::BadRequest("MVP supports IDR only".into()));
    }
    let timezone = command
        .timezone
        .unwrap_or_else(|| "Asia/Jakarta".to_string());
    if timezone.trim().is_empty() {
        return Err(AppError::BadRequest("timezone is required".into()));
    }
    let store_currency = command.store_currency.unwrap_or_else(|| currency.clone());
    if !store_currency.eq_ignore_ascii_case("IDR") {
        return Err(AppError::BadRequest("MVP supports IDR only".into()));
    }
    let store_timezone = command.store_timezone.unwrap_or_else(|| timezone.clone());
    if store_timezone.trim().is_empty() {
        return Err(AppError::BadRequest("store timezone is required".into()));
    }
    let tax_rate_minor_units = command.tax_rate_minor_units.unwrap_or(0);
    if tax_rate_minor_units < 0 {
        return Err(AppError::BadRequest(
            "tax rate must not be negative".into(),
        ));
    }

    let owner_password_hash = hasher.hash(&command.owner_password)?;
    let organization_id = Uuid::new_v4();
    let owner_user_id = Uuid::new_v4();
    let store_id = Uuid::new_v4();

    let onboarding = OrganizationOnboarding {
        organization_id,
        name,
        currency,
        timezone,
        owner_user_id,
        owner_email: owner_email.clone(),
        owner_password_hash,
        store_id,
        store_name: store_name.clone(),
        store_currency,
        store_timezone,
        tax_rate_minor_units,
    };

    let created = platform
        .create_organization_with_owner_and_store(&onboarding)
        .await?;

    Ok(OnboardOrganizationResult {
        organization: created.profile,
        owner_user_id: created.owner_user_id,
        owner_email,
        store_id,
        store_name,
    })
}

/// View an Organization's profile metadata.
pub async fn find_organization_profile(
    platform: &dyn PlatformRepository,
    organization_id: Uuid,
) -> Result<OrganizationProfile, AppError> {
    platform
        .find_organization_profile(organization_id)
        .await?
        .ok_or_else(|| AppError::NotFound("organization not found".into()))
}

/// Suspend an Organization.
pub async fn suspend_organization(
    platform: &dyn PlatformRepository,
    organization_id: Uuid,
) -> Result<OrganizationProfile, AppError> {
    platform
        .suspend_organization(organization_id)
        .await?
        .ok_or_else(|| AppError::NotFound("organization not found".into()))
}
