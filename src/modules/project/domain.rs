use std::fmt;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::shared::domain::{Ctx, Page, PageRequest};

// ---------- ids and values ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectId(pub Uuid);

impl ProjectId {
    pub fn generate() -> Self {
        Self(Uuid::now_v7())
    }

    /// The same id every time for one user's inbox, so creating it twice is caught by the store.
    pub fn inbox_of(owner_id: Uuid) -> Self {
        Self(Uuid::new_v5(&owner_id, b"inbox"))
    }
}

impl fmt::Display for ProjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// 1–200 characters after trimming.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectName(String);

impl ProjectName {
    pub const MAX_LEN: usize = 200;

    pub fn parse(raw: &str) -> Result<Self, ProjectError> {
        let name = raw.trim();
        if name.is_empty() || name.chars().count() > Self::MAX_LEN {
            return Err(ProjectError::InvalidName);
        }
        Ok(Self(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// ---------- entity ----------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub id: ProjectId,
    pub owner_id: Uuid,
    pub name: ProjectName,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// The stored version this entity was read at (1 on create). Repositories bump it on
    /// every save and refuse a save from an older version, so concurrent edits can't overwrite each other.
    pub version: i32,
}

impl Project {
    pub fn new(owner_id: Uuid, name: ProjectName, description: Option<String>, now: DateTime<Utc>) -> Self {
        Self { id: ProjectId::generate(), owner_id, name, description, created_at: now, updated_at: now, version: 1 }
    }

    /// Returns whether anything changed; `updated_at` moves only then.
    pub fn apply(&mut self, patch: ProjectPatch, now: DateTime<Utc>) -> bool {
        let before = (self.name.clone(), self.description.clone());
        if let Some(name) = patch.name {
            self.name = name;
        }
        if let Some(description) = patch.description {
            self.description = description;
        }
        let changed = (&self.name, &self.description) != (&before.0, &before.1);
        if changed {
            self.updated_at = now;
        }
        changed
    }
}

/// Fields to change. `description: Some(None)` clears it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectPatch {
    pub name: Option<ProjectName>,
    pub description: Option<Option<String>>,
}

// ---------- policy ----------

/// Owners and admins may see and change a project.
/// Others get `NotFound`, so they can't learn which ids exist.
pub fn can_access(ctx: &Ctx, project: &Project) -> Result<(), ProjectError> {
    if ctx.is_admin() || ctx.user_id() == Some(project.owner_id) { Ok(()) } else { Err(ProjectError::NotFound) }
}

// ---------- errors ----------

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ProjectError {
    #[error("project not found")]
    NotFound,
    #[error("project name must be 1 to 200 characters")]
    InvalidName,
    #[error("only a logged-in user can do this")]
    NotAllowed,
    #[error("project was changed by someone else; reload and try again")]
    Conflict,
    #[error("project already exists")]
    AlreadyExists,
    #[error("storage unavailable")]
    Unavailable,
}

// ---------- outputs ----------

#[async_trait]
pub trait ProjectRepository: Send + Sync {
    /// `AlreadyExists` if a project with this id is stored already.
    async fn insert(&self, project: &Project) -> Result<(), ProjectError>;
    async fn get(&self, id: ProjectId) -> Result<Option<Project>, ProjectError>;
    /// Saves only if the stored row is still at `project.version`; returns it with the new version.
    /// Missing row: `NotFound`. Changed since it was read: `Conflict`.
    async fn update(&self, project: &Project) -> Result<Project, ProjectError>;
    async fn delete(&self, id: ProjectId) -> Result<(), ProjectError>;
    /// Newest first (ties broken by id).
    async fn list_by_owner(&self, owner_id: Uuid, page: PageRequest) -> Result<Page<Project>, ProjectError>;
}
