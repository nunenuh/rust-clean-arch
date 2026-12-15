use std::sync::Arc;

use super::domain::{Project, ProjectError, ProjectId, ProjectName, ProjectPatch, ProjectRepository, can_access};
use uuid::Uuid;

use crate::shared::domain::{Clock, Ctx, Page, PageRequest};

// ---------- create ----------

pub struct CreateProjectInput {
    pub name: String,
    pub description: Option<String>,
}

pub struct CreateProject {
    projects: Arc<dyn ProjectRepository>,
    clock: Arc<dyn Clock>,
}

impl CreateProject {
    pub fn new(projects: Arc<dyn ProjectRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { projects, clock }
    }

    #[tracing::instrument(skip(self, input), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, input: CreateProjectInput) -> Result<Project, ProjectError> {
        // 1. validate
        let name = ProjectName::parse(&input.name)?;
        let owner_id = ctx.user_id().ok_or(ProjectError::NotAllowed)?;
        // 3. decide
        let project = Project::new(owner_id, name, input.description, self.clock.now());
        // 5. write
        self.projects.insert(&project).await?;
        // 7. return
        Ok(project)
    }
}

// ---------- get ----------

pub struct GetProject {
    projects: Arc<dyn ProjectRepository>,
}

impl GetProject {
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    /// Also used by other modules (through their own lookup trait) to check access.
    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, id: ProjectId) -> Result<Project, ProjectError> {
        let project = self.projects.get(id).await?.ok_or(ProjectError::NotFound)?;
        can_access(ctx, &project)?;
        Ok(project)
    }
}

// ---------- list ----------

pub struct ListProjects {
    projects: Arc<dyn ProjectRepository>,
}

impl ListProjects {
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    /// The caller's own projects.
    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, page: PageRequest) -> Result<Page<Project>, ProjectError> {
        let owner_id = ctx.user_id().ok_or(ProjectError::NotAllowed)?;
        self.projects.list_by_owner(owner_id, page).await
    }
}

// ---------- update ----------

pub struct UpdateProjectInput {
    pub id: ProjectId,
    pub name: Option<String>,
    pub description: Option<Option<String>>,
}

pub struct UpdateProject {
    projects: Arc<dyn ProjectRepository>,
    clock: Arc<dyn Clock>,
}

impl UpdateProject {
    pub fn new(projects: Arc<dyn ProjectRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { projects, clock }
    }

    #[tracing::instrument(skip(self, input), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, input: UpdateProjectInput) -> Result<Project, ProjectError> {
        // 1. validate
        let patch = ProjectPatch {
            name: input.name.as_deref().map(ProjectName::parse).transpose()?,
            description: input.description,
        };
        // 2. load
        let mut project = self.projects.get(input.id).await?.ok_or(ProjectError::NotFound)?;
        // 3. decide
        can_access(ctx, &project)?;
        if !project.apply(patch, self.clock.now()) {
            return Ok(project); // nothing to change: no write, no new version
        }
        // 5. write
        self.projects.update(&project).await
    }
}

// ---------- delete ----------

pub struct DeleteProject {
    projects: Arc<dyn ProjectRepository>,
}

impl DeleteProject {
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    /// Deletes the project and (by foreign key) its todos.
    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, id: ProjectId) -> Result<(), ProjectError> {
        let project = self.projects.get(id).await?.ok_or(ProjectError::NotFound)?;
        can_access(ctx, &project)?;
        self.projects.delete(id).await
    }
}

// ---------- create inbox (from the `user.registered` event) ----------

/// Every new user gets an "Inbox" project. Safe to run twice: the inbox id comes from the
/// user id, so a second run finds it already stored (ADR 0009 Idempotent async inputs).
pub struct CreateInbox {
    projects: Arc<dyn ProjectRepository>,
    clock: Arc<dyn Clock>,
}

impl CreateInbox {
    pub fn new(projects: Arc<dyn ProjectRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { projects, clock }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, owner_id: Uuid) -> Result<(), ProjectError> {
        if !ctx.is_admin() {
            return Err(ProjectError::NotAllowed); // the app (System) runs this, never a user
        }
        let name = ProjectName::parse("Inbox")?;
        let inbox =
            Project { id: ProjectId::inbox_of(owner_id), ..Project::new(owner_id, name, None, self.clock.now()) };
        match self.projects.insert(&inbox).await {
            Ok(()) | Err(ProjectError::AlreadyExists) => Ok(()),
            Err(e) => Err(e),
        }
    }
}
