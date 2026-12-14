use std::collections::HashSet;
use std::sync::Mutex;

use async_trait::async_trait;
use uuid::Uuid;

use crate::modules::todo::domain::{ProjectLookup, TodoError};
use crate::shared::domain::Ctx;

/// Projects the caller may use: (user id, project id) pairs.
#[derive(Default)]
pub(super) struct FakeProjects(Mutex<HashSet<(Uuid, Uuid)>>);

impl FakeProjects {
    pub(super) fn grant(&self, user: Uuid, project: Uuid) {
        self.0.lock().unwrap().insert((user, project));
    }
}

#[async_trait]
impl ProjectLookup for FakeProjects {
    async fn ensure_access(&self, ctx: &Ctx, project_id: Uuid) -> Result<(), TodoError> {
        let allowed = ctx.user_id().is_some_and(|u| self.0.lock().unwrap().contains(&(u, project_id)));
        if allowed { Ok(()) } else { Err(TodoError::ProjectNotFound) }
    }
}
