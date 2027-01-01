use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::header::AUTHORIZATION;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use nukar_application::ports::ScopedContext;
use nukar_common::AppError;

use crate::error::ApiError;
use crate::state::AppState;

/// Verify the Bearer JWT, establish the request-scoped PostgreSQL RLS context
/// from the verified active-Organization claim (never from a client-sent
/// header/parameter), and attach both the verified EffectiveAccess claim and
/// the scoped context to the request.
pub async fn require_auth(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let header = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    let Some(header) = header else {
        return ApiError(AppError::Unauthorized(
            "missing Authorization header".into(),
        ))
        .into_response();
    };
    let Some(token) = header.strip_prefix("Bearer ") else {
        return ApiError(AppError::Unauthorized("expected Bearer token".into())).into_response();
    };

    let access = match state.token_service.verify(token) {
        Ok(access) => access,
        Err(error) => return ApiError(error).into_response(),
    };

    let context = match state
        .rls_contexts
        .begin(access.active_organization_id)
        .await
    {
        Ok(context) => context,
        Err(error) => return ApiError(error).into_response(),
    };

    request.extensions_mut().insert(access);
    request.extensions_mut().insert(context.clone());

    let response = next.run(request).await;
    if let Err(error) = context.finish().await {
        return ApiError(error).into_response();
    }
    response
}

/// Helper type for handlers to extract the request-scoped RLS context.
pub type RequestScope = Arc<dyn ScopedContext>;
