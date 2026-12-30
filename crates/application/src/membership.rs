use std::collections::HashSet;

use uuid::Uuid;

use nukar_common::AppError;

use crate::normalize_email;
use crate::ports::{CreatedCashierMembership, MembershipRepository, NewCashierMembership, PasswordHasher};

#[derive(Debug, Clone)]
pub struct CreateCashierMembershipCommand {
    pub email: String,
    pub password: String,
    pub store_ids: Vec<Uuid>,
}

/// Create a Cashier Membership for an Organization with assigned Store scopes.
/// If the User already exists platform-wide (same email), attach the Membership
/// without overwriting their credentials (multi-Organization Membership).
pub async fn create_cashier_membership(
    repo: &dyn MembershipRepository,
    hasher: &dyn PasswordHasher,
    organization_id: Uuid,
    command: CreateCashierMembershipCommand,
) -> Result<CreatedCashierMembership, AppError> {
    let email = normalize_email(&command.email);
    if email.is_empty() || !email.contains('@') {
        return Err(AppError::BadRequest("valid email is required".into()));
    }
    if command.password.len() < 8 {
        return Err(AppError::BadRequest(
            "password must be at least 8 characters".into(),
        ));
    }

    let mut seen = HashSet::new();
    let mut store_ids = Vec::new();
    for store_id in command.store_ids {
        if seen.insert(store_id) {
            store_ids.push(store_id);
        }
    }
    if store_ids.is_empty() {
        return Err(AppError::BadRequest(
            "at least one store_id is required".into(),
        ));
    }

    let password_hash = hasher.hash(&command.password)?;
    let new_membership = NewCashierMembership {
        email,
        password_hash,
        store_ids,
    };
    repo.create_cashier_membership(organization_id, &new_membership)
        .await
}
