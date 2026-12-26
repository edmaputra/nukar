// Endpoint routing (Axum): auth, catalog, orders, shifts, payments, voids/refunds, reports.

use axum::{routing::get, Router};

use crate::handlers;

/// Build the HTTP application router.
pub fn router() -> Router {
    Router::new().route("/health", get(handlers::health))
}
