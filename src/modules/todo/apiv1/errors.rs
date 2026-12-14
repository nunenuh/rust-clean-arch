use axum::http::StatusCode;

use crate::http::ApiError;
use crate::modules::todo::domain::TodoError;

impl From<TodoError> for ApiError {
    fn from(e: TodoError) -> Self {
        match e {
            TodoError::NotFound => Self::new(StatusCode::NOT_FOUND, "TODO_NOT_FOUND", e),
            TodoError::ProjectNotFound => Self::new(StatusCode::NOT_FOUND, "TODO_PROJECT_NOT_FOUND", e),
            TodoError::InvalidTitle => Self::new(StatusCode::UNPROCESSABLE_ENTITY, "TODO_INVALID_TITLE", e),
            TodoError::AlreadyDone => Self::new(StatusCode::CONFLICT, "TODO_ALREADY_DONE", e),
            TodoError::AlreadyStarted => Self::new(StatusCode::CONFLICT, "TODO_ALREADY_STARTED", e),
            TodoError::NotRunning => Self::new(StatusCode::CONFLICT, "TODO_NOT_RUNNING", e),
            TodoError::Conflict => Self::new(StatusCode::CONFLICT, "TODO_CONFLICT", e),
            TodoError::Unavailable => Self::internal(e),
        }
    }
}
