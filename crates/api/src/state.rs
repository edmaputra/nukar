use std::sync::Arc;

use nukar_application::ports::{
    IdentityRepository, OrganizationRepository, PasswordHasher, TokenService,
};

/// Application state shared by Axum handlers and middleware. Holds application
/// ports only; concrete adapters are wired in the server composition root.
#[derive(Clone)]
pub struct AppState {
    pub identity: Arc<dyn IdentityRepository>,
    pub organizations: Arc<dyn OrganizationRepository>,
    pub password_hasher: Arc<dyn PasswordHasher>,
    pub token_service: Arc<dyn TokenService>,
}
