use std::collections::HashSet;

use uuid::Uuid;

use nukar_common::AppError;

use crate::ports::{
    CreatedCashierMembership, MembershipRepository, NewCashierMembership, PasswordHasher,
};
use crate::validate_email;

#[derive(Debug, Clone)]
pub struct CreateCashierMembershipCommand {
    pub email: String,
    pub password: Option<String>,
    pub store_ids: Vec<Uuid>,
}

/// Create a Cashier Membership for an Organization with assigned Store scopes.
/// If the User already exists platform-wide (same email), attach the Membership
/// without overwriting their credentials (multi-Organization Membership); the
/// password is only required for a new User.
pub async fn create_cashier_membership(
    repo: &dyn MembershipRepository,
    hasher: &dyn PasswordHasher,
    organization_id: Uuid,
    command: CreateCashierMembershipCommand,
) -> Result<CreatedCashierMembership, AppError> {
    let email = validate_email(&command.email)?;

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

    let password_hash = match command.password {
        Some(password) => {
            if password.len() < 8 {
                return Err(AppError::BadRequest(
                    "password must be at least 8 characters".into(),
                ));
            }
            Some(hasher.hash(&password)?)
        }
        None => None,
    };

    let new_membership = NewCashierMembership {
        email,
        password_hash,
        store_ids,
    };
    repo.create_cashier_membership(organization_id, &new_membership)
        .await
}
