pub mod authentication;
pub mod authorization;
pub mod catalog;
pub mod membership;
pub mod onboarding;
pub mod ports;
pub mod shift;
pub mod use_cases;

/// Canonical email normalization for login and onboarding.
pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

/// Validate and normalize an email address.
pub fn validate_email(email: &str) -> Result<String, nukar_common::AppError> {
    let email = normalize_email(email);
    if email.is_empty() || !email.contains('@') {
        return Err(nukar_common::AppError::BadRequest(
            "valid email is required".into(),
        ));
    }
    Ok(email)
}

/// Shared credential validation for onboarding and Cashier provisioning.
pub fn validate_email_and_password(
    email: &str,
    password: &str,
) -> Result<String, nukar_common::AppError> {
    let email = validate_email(email)?;
    if password.len() < 8 {
        return Err(nukar_common::AppError::BadRequest(
            "password must be at least 8 characters".into(),
        ));
    }
    Ok(email)
}
