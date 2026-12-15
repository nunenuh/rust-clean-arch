use std::fmt;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::shared::domain::{Ctx, Page, PageRequest};

// ---------- ids and values ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TodoId(pub Uuid);

impl TodoId {
    pub fn generate() -> Self {
        Self(Uuid::now_v7())
    }
}

impl fmt::Display for TodoId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// 1–200 characters after trimming.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoTitle(String);

impl TodoTitle {
    pub const MAX_LEN: usize = 200;

    pub fn parse(raw: &str) -> Result<Self, TodoError> {
        let title = raw.trim();
        if title.is_empty() || title.chars().count() > Self::MAX_LEN {
            return Err(TodoError::InvalidTitle);
        }
        Ok(Self(title.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// ---------- entity ----------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Todo {
    pub id: TodoId,
    /// The owning project. A plain id: `todo` does not depend on `project`'s types.
    pub project_id: Uuid,
    pub title: TodoTitle,
    pub description: Option<String>,
    pub done: bool,
    pub started_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// The stored version this entity was read at (1 on create). Repositories bump it on
    /// every save and refuse a save from an older version, so concurrent edits can't overwrite each other.
    pub version: i32,
}

impl Todo {
    pub fn new(project_id: Uuid, title: TodoTitle, description: Option<String>, now: DateTime<Utc>) -> Self {
        Self {
            id: TodoId::generate(),
            project_id,
            title,
            description,
            done: false,
            started_at: None,
            ended_at: None,
            created_at: now,
            updated_at: now,
            version: 1,
        }
    }

    pub fn is_running(&self) -> bool {
        self.started_at.is_some() && self.ended_at.is_none()
    }

    /// Start the timer. Not allowed when done or already started.
    pub fn start(&mut self, now: DateTime<Utc>) -> Result<(), TodoError> {
        if self.done {
            return Err(TodoError::AlreadyDone);
        }
        if self.started_at.is_some() {
            return Err(TodoError::AlreadyStarted);
        }
        self.started_at = Some(now);
        self.updated_at = now;
        Ok(())
    }

    /// Stop a running timer.
    pub fn stop(&mut self, now: DateTime<Utc>) -> Result<(), TodoError> {
        if !self.is_running() {
            return Err(TodoError::NotRunning);
        }
        self.ended_at = Some(now);
        self.updated_at = now;
        Ok(())
    }

    /// Mark as done. A running timer is stopped.
    pub fn mark_done(&mut self, now: DateTime<Utc>) -> Result<(), TodoError> {
        if self.done {
            return Err(TodoError::AlreadyDone);
        }
        if self.is_running() {
            self.ended_at = Some(now);
        }
        self.done = true;
        self.updated_at = now;
        Ok(())
    }

    /// Returns whether anything changed; `updated_at` moves only then.
    pub fn apply(&mut self, patch: TodoPatch, now: DateTime<Utc>) -> bool {
        let before = (self.title.clone(), self.description.clone());
        if let Some(title) = patch.title {
            self.title = title;
        }
        if let Some(description) = patch.description {
            self.description = description;
        }
        let changed = (&self.title, &self.description) != (&before.0, &before.1);
        if changed {
            self.updated_at = now;
        }
        changed
    }
}

/// Fields to change. `description: Some(None)` clears it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TodoPatch {
    pub title: Option<TodoTitle>,
    pub description: Option<Option<String>>,
}

// ---------- errors ----------

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum TodoError {
    #[error("todo not found")]
    NotFound,
    #[error("project not found")]
    ProjectNotFound,
    #[error("todo title must be 1 to 200 characters")]
    InvalidTitle,
    #[error("todo is already done")]
    AlreadyDone,
    #[error("todo timer was already started")]
    AlreadyStarted,
    #[error("todo timer is not running")]
    NotRunning,
    #[error("todo was changed by someone else; reload and try again")]
    Conflict,
    #[error("storage unavailable")]
    Unavailable,
}

// ---------- outputs ----------

#[async_trait]
pub trait TodoRepository: Send + Sync {
    /// The project is gone (deleted meanwhile): `ProjectNotFound`.
    async fn insert(&self, todo: &Todo) -> Result<(), TodoError>;
    async fn get(&self, id: TodoId) -> Result<Option<Todo>, TodoError>;
    /// Saves only if the stored row is still at `todo.version`; returns it with the new version.
    /// Missing row: `NotFound`. Changed since it was read: `Conflict`.
    async fn update(&self, todo: &Todo) -> Result<Todo, TodoError>;
    async fn delete(&self, id: TodoId) -> Result<(), TodoError>;
    /// Oldest first.
    async fn list_by_project(&self, project_id: Uuid, page: PageRequest) -> Result<Page<Todo>, TodoError>;
}

/// What `todo` needs from `project`: "may this caller use this project?"
/// Owned by `todo`, implemented in `todo/services.rs` (ADR 0006 Calls between modules).
#[async_trait]
pub trait ProjectLookup: Send + Sync {
    async fn ensure_access(&self, ctx: &Ctx, project_id: Uuid) -> Result<(), TodoError>;
}
