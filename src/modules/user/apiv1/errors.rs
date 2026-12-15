use axum::http::StatusCode;

use crate::http::ApiError;
use crate::modules::user::domain::UserError;

impl From<UserError> for ApiError {
    fn from(e: UserError) -> Self {
        match e {
            UserError::NotFound => Self::new(StatusCode::NOT_FOUND, "USER_NOT_FOUND", e),
            UserError::EmailTaken => Self::new(StatusCode::CONFLICT, "USER_EMAIL_TAKEN", e),
            UserError::InvalidEmail => Self::new(StatusCode::UNPROCESSABLE_ENTITY, "USER_INVALID_EMAIL", e),
            UserError::InvalidPassword => Self::new(StatusCode::UNPROCESSABLE_ENTITY, "USER_INVALID_PASSWORD", e),
            UserError::InvalidCredentials => Self::new(StatusCode::UNAUTHORIZED, "USER_INVALID_CREDENTIALS", e),
            UserError::NotAllowed => Self::new(StatusCode::FORBIDDEN, "USER_NOT_ALLOWED", e),
            UserError::CannotChangeOwnRole => Self::new(StatusCode::CONFLICT, "USER_CANNOT_CHANGE_OWN_ROLE", e),
            UserError::Conflict => Self::new(StatusCode::CONFLICT, "USER_CONFLICT", e),
            UserError::Unavailable => Self::internal(e),
        }
    }
}
