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
        .route(
            "/api/v1/categories",
            get(handlers::list_categories).post(handlers::create_category),
        )
        .route(
            "/api/v1/products",
            get(handlers::list_products).post(handlers::create_product),
        )
        .route(
            "/api/v1/products/{product_id}",
            get(handlers::get_product).delete(handlers::delete_product),
        )
        .route(
            "/api/v1/products/{product_id}/deactivate",
            post(handlers::deactivate_product),
        )
        .route(
            "/api/v1/products/{product_id}/variants",
            post(handlers::add_variant),
        )
        .route(
            "/api/v1/products/{product_id}/modifier-groups",
            post(handlers::add_modifier_group),
        )
        .route(
            "/api/v1/modifier-groups/{group_id}/modifiers",
            post(handlers::add_modifier),
        )
        .route(
            "/api/v1/variants/{variant_id}",
            axum::routing::delete(handlers::delete_variant),
        )
        .route(
            "/api/v1/variants/{variant_id}/deactivate",
            post(handlers::deactivate_variant),
        )
        .route(
            "/api/v1/memberships",
            post(handlers::create_cashier_membership),
        )
        .route("/api/v1/shifts/open", post(handlers::open_shift))
        .route(
            "/api/v1/shifts/{shift_id}/close",
            post(handlers::close_shift),
        )
        .route("/api/v1/shifts/current", get(handlers::current_shift))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_auth))
        .with_state(state.clone());

    Router::new()
        .route("/health", get(handlers::health))
        .route("/api/v1/auth/login", post(handlers::login))
        .with_state(state)
        .merge(protected)
}
