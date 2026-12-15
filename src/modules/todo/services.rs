use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use super::domain::{ProjectLookup, TodoError};
use crate::modules::project::domain::{ProjectError, ProjectId};
use crate::modules::project::usecases::GetProject;
use crate::shared::domain::Ctx;

/// Implements `todo`'s `ProjectLookup` with `project`'s public `GetProject` usecase.
pub struct ProjectLookupAdapter {
    get_project: Arc<GetProject>,
}

impl ProjectLookupAdapter {
    pub fn new(get_project: Arc<GetProject>) -> Self {
        Self { get_project }
    }
}

#[async_trait]
impl ProjectLookup for ProjectLookupAdapter {
    async fn ensure_access(&self, ctx: &Ctx, project_id: Uuid) -> Result<(), TodoError> {
        match self.get_project.execute(ctx, ProjectId(project_id)).await {
            Ok(_) => Ok(()),
            // A read never conflicts or collides; listed so a new variant forces a decision here.
            Err(ProjectError::Unavailable | ProjectError::Conflict | ProjectError::AlreadyExists) => {
                Err(TodoError::Unavailable)
            }
            Err(ProjectError::NotFound | ProjectError::NotAllowed | ProjectError::InvalidName) => {
                Err(TodoError::ProjectNotFound)
            }
        }
    }
}
