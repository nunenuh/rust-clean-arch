use axum::http::StatusCode;

use crate::http::ApiError;
use crate::modules::project::domain::ProjectError;

impl From<ProjectError> for ApiError {
    fn from(e: ProjectError) -> Self {
        match e {
            ProjectError::NotFound => Self::new(StatusCode::NOT_FOUND, "PROJECT_NOT_FOUND", e),
            ProjectError::InvalidName => Self::new(StatusCode::UNPROCESSABLE_ENTITY, "PROJECT_INVALID_NAME", e),
            ProjectError::NotAllowed => Self::new(StatusCode::FORBIDDEN, "PROJECT_NOT_ALLOWED", e),
            ProjectError::AlreadyExists => Self::new(StatusCode::CONFLICT, "PROJECT_ALREADY_EXISTS", e),
            ProjectError::Conflict => Self::new(StatusCode::CONFLICT, "PROJECT_CONFLICT", e),
            ProjectError::Unavailable => Self::internal(e),
        }
    }
}
