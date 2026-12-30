use std::sync::Arc;

use nukar_application::ports::{
    CatalogRepository, IdentityRepository, MembershipRepository, PasswordHasher,
    PlatformRepository, RlsContextFactory, ShiftRepository, TokenService,
};

/// Application state shared by Axum handlers and middleware. Holds application
/// ports only; concrete adapters are wired in the server composition root.
#[derive(Clone)]
pub struct AppState {
    pub identity: Arc<dyn IdentityRepository>,
    pub password_hasher: Arc<dyn PasswordHasher>,
    pub token_service: Arc<dyn TokenService>,
    pub rls_contexts: Arc<dyn RlsContextFactory>,
    pub platform: Arc<dyn PlatformRepository>,
    pub catalog: Arc<dyn CatalogRepository>,
    pub memberships: Arc<dyn MembershipRepository>,
    pub shifts: Arc<dyn ShiftRepository>,
}
