use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde_json::Value;
use uuid::Uuid;

/// A message a worker has claimed. Nobody else gets it until `locked_until` passes.
#[derive(Debug, Clone, PartialEq)]
pub struct Claimed {
    pub id: Uuid,
    pub kind: String,
    pub is_event: bool,
    pub payload: Value,
    /// Including this run.
    pub attempts: i32,
    pub max_attempts: i32,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("job queue unavailable")]
pub struct QueueError;

/// The `jobs` table, as the worker sees it.
#[async_trait]
pub trait Queue: Send + Sync {
    /// Up to `limit` due, pending messages, locked for `lock_for`, attempts counted.
    /// Several workers never claim the same row.
    async fn claim(&self, limit: u64, now: DateTime<Utc>, lock_for: Duration) -> Result<Vec<Claimed>, QueueError>;
    async fn done(&self, id: Uuid, now: DateTime<Utc>) -> Result<(), QueueError>;
    /// `retry_at: None` marks it dead (the dead-letter store); the error is kept either way.
    async fn failed(
        &self,
        id: Uuid,
        error: &str,
        retry_at: Option<DateTime<Utc>>,
        now: DateTime<Utc>,
    ) -> Result<(), QueueError>;
    /// Add a job unless one with `dedupe_key` exists already (scheduled jobs).
    async fn schedule(&self, kind: &str, dedupe_key: &str, now: DateTime<Utc>) -> Result<(), QueueError>;
}
