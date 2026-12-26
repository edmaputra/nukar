use std::sync::Arc;

use axum::Router;
use sqlx::PgPool;

use nukar_api::state::AppState;
use nukar_infrastructure::auth::{BcryptPasswordHasher, JwtTokenService};
use nukar_infrastructure::persistence::postgres::{
    PostgresIdentityRepository, PostgresOrganizationRepository,
};

/// Compose the HTTP application from concrete infrastructure adapters.
/// Kept here (not in `api`) so the presentation layer only depends on ports.
pub fn build_app(pool: PgPool, jwt_secret: String, token_ttl_seconds: u64) -> Router {
    let state = AppState {
        identity: Arc::new(PostgresIdentityRepository::new(pool.clone())),
        organizations: Arc::new(PostgresOrganizationRepository::new(pool)),
        password_hasher: Arc::new(BcryptPasswordHasher),
        token_service: Arc::new(JwtTokenService::new(jwt_secret, token_ttl_seconds)),
    };
    nukar_api::routes::router(state)
}
