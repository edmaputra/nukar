use actix_web::{HttpResponse, ResponseError};
use std::fmt;

#[derive(Debug)]
pub enum ApiError {
    InternalError(String),
    BadRequest(String),
    NotFound(String),
    ValidationError(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::InternalError(msg) => write!(f, "Internal server error: {}", msg),
            ApiError::BadRequest(msg) => write!(f, "Bad request: {}", msg),
            ApiError::NotFound(msg) => write!(f, "Not found: {}", msg),
            ApiError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
        }
    }
}

impl ResponseError for ApiError {
    fn error_response(&self) -> HttpResponse {
        match self {
            ApiError::InternalError(msg) => {
                HttpResponse::InternalServerError().json(
                    crate::presentation::api::dto::ApiResponse::<()>::error(msg.clone())
                )
            }
            ApiError::BadRequest(msg) => {
                HttpResponse::BadRequest().json(
                    crate::presentation::api::dto::ApiResponse::<()>::error(msg.clone())
                )
            }
            ApiError::NotFound(msg) => {
                HttpResponse::NotFound().json(
                    crate::presentation::api::dto::ApiResponse::<()>::error(msg.clone())
                )
            }
            ApiError::ValidationError(msg) => {
                HttpResponse::UnprocessableEntity().json(
                    crate::presentation::api::dto::ApiResponse::<()>::error(msg.clone())
                )
            }
        }
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(error: anyhow::Error) -> Self {
        ApiError::InternalError(error.to_string())
    }
}

pub type ApiResult<T> = Result<T, ApiError>;
