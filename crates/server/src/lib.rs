use std::sync::Arc;

use axum::Router;
use sqlx::PgPool;

use nukar_api::state::AppState;
use nukar_infrastructure::auth::{BcryptPasswordHasher, JwtTokenService};
use nukar_infrastructure::persistence::postgres::{
    PostgresCatalogRepository, PostgresIdentityRepository, PostgresMembershipRepository,
    PostgresPlatformRepository, PostgresRlsContextFactory, PostgresShiftRepository,
};

/// Compose the HTTP application from concrete infrastructure adapters.
/// Kept here (not in `api`) so the presentation layer only depends on ports.
pub fn build_app(pool: PgPool, jwt_secret: String, token_ttl_seconds: u64) -> Router {
    let state = AppState {
        identity: Arc::new(PostgresIdentityRepository::new(pool.clone())),
        password_hasher: Arc::new(BcryptPasswordHasher::default()),
        token_service: Arc::new(JwtTokenService::new(jwt_secret, token_ttl_seconds)),
        rls_contexts: Arc::new(PostgresRlsContextFactory::new(pool.clone())),
        platform: Arc::new(PostgresPlatformRepository::new(pool.clone())),
        catalog: Arc::new(PostgresCatalogRepository::new(pool.clone())),
        memberships: Arc::new(PostgresMembershipRepository::new(pool.clone())),
        shifts: Arc::new(PostgresShiftRepository::new(pool)),
    };
    nukar_api::routes::router(state)
}
