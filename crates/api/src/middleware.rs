use axum::extract::{Request, State};
use axum::http::header::AUTHORIZATION;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use nukar_common::AppError;

use crate::error::ApiError;
use crate::state::AppState;

/// Verify the Bearer JWT and attach its verified EffectiveAccess claim to the
/// request. The active Organization used for RLS context always comes from this
/// verified claim, never from a client-sent header/parameter.
pub async fn require_auth(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let header = request.headers().get(AUTHORIZATION).and_then(|value| value.to_str().ok());
    let Some(header) = header else {
        return ApiError(AppError::Unauthorized("missing Authorization header".into()))
            .into_response();
    };
    let Some(token) = header.strip_prefix("Bearer ") else {
        return ApiError(AppError::Unauthorized("expected Bearer token".into())).into_response();
    };

    match state.token_service.verify(token) {
        Ok(access) => {
            request.extensions_mut().insert(access);
            next.run(request).await
        }
        Err(error) => ApiError(error).into_response(),
    }
}
