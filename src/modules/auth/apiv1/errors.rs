use axum::http::StatusCode;

use crate::http::ApiError;
use crate::modules::auth::domain::AuthError;

impl From<AuthError> for ApiError {
    fn from(e: AuthError) -> Self {
        match e {
            AuthError::InvalidCredentials => Self::new(StatusCode::UNAUTHORIZED, "AUTH_INVALID_CREDENTIALS", e),
            AuthError::InvalidToken => Self::new(StatusCode::UNAUTHORIZED, "AUTH_INVALID_TOKEN", e),
            AuthError::Unavailable => Self::internal(e),
        }
    }
}
