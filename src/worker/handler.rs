use async_trait::async_trait;
use serde_json::Value;

/// One job or event handler: a module's async input. Parses the payload, calls one usecase.
/// Must be safe to run twice with the same payload (ADR 0009 Idempotent async inputs).
#[async_trait]
pub trait Handler: Send + Sync {
    async fn handle(&self, payload: &Value) -> Result<(), HandlerError>;
}

/// Why a handler failed. Stored in `jobs.last_error`; the job is retried, then marked dead.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct HandlerError(pub String);

impl HandlerError {
    pub fn new(reason: impl std::fmt::Display) -> Self {
        Self(reason.to_string())
    }
}
