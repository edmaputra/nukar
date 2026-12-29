// Endpoint routing (Axum): auth, platform onboarding, catalog, orders, shifts,
// payments, voids/refunds, reports.

use axum::middleware;
use axum::routing::{get, post};
use axum::Router;

use crate::auth_guard::require_auth;
use crate::handlers;
use crate::state::AppState;

/// Build the HTTP application router.
pub fn router(state: AppState) -> Router {
    let protected = Router::new()
        .route("/api/v1/auth/me", get(handlers::me))
        .route(
            "/api/v1/auth/switch-organization",
            post(handlers::switch_organization),
        )
        .route(
            "/api/v1/platform/organizations",
            post(handlers::create_organization),
        )
        .route(
            "/api/v1/platform/organizations/{organization_id}",
            get(handlers::get_organization_profile),
        )
        .route(
            "/api/v1/platform/organizations/{organization_id}/suspend",
            post(handlers::suspend_organization),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), require_auth))
        .with_state(state.clone());

    Router::new()
        .route("/health", get(handlers::health))
        .route("/api/v1/auth/login", post(handlers::login))
        .with_state(state)
        .merge(protected)
}
