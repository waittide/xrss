use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;
use xrss_core::DomainError;

#[derive(Debug)]
pub struct ApiError(pub DomainError);

impl From<DomainError> for ApiError {
    fn from(value: DomainError) -> Self {
        Self(value)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, msg) = match self.0 {
            DomainError::Validation(m) => (StatusCode::BAD_REQUEST, m),
            DomainError::NotFound(m) => (StatusCode::NOT_FOUND, m),
            DomainError::Conflict(m) => (StatusCode::CONFLICT, m),
            DomainError::Unauthorized(m) => (StatusCode::UNAUTHORIZED, m),
            DomainError::Forbidden(m) => (StatusCode::FORBIDDEN, m),
            DomainError::Network(m) => (StatusCode::BAD_GATEWAY, m),
            DomainError::Parse(m) => (StatusCode::UNPROCESSABLE_ENTITY, m),
            DomainError::Persistence(m) | DomainError::Internal(m) => {
                (StatusCode::INTERNAL_SERVER_ERROR, m)
            }
        };
        (status, Json(json!({ "error_message": msg }))).into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;
