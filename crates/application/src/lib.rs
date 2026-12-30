pub mod authentication;
pub mod authorization;
pub mod catalog;
pub mod membership;
pub mod onboarding;
pub mod ports;
pub mod use_cases;

/// Canonical email normalization for login and onboarding.
pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}
