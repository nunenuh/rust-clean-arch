use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use uuid::Uuid;

use crate::modules::project::domain::{Project, ProjectError, ProjectId, ProjectRepository};
use crate::shared::domain::{Page, PageRequest};

/// In-memory repository, tests only (ADR 0017 In-memory repositories are for tests only).
#[derive(Default)]
pub(crate) struct MemoryProjectRepository {
    rows: Mutex<HashMap<ProjectId, Project>>,
}

#[async_trait]
impl ProjectRepository for MemoryProjectRepository {
    async fn insert(&self, p: &Project) -> Result<(), ProjectError> {
        let mut rows = self.rows.lock().unwrap();
        if rows.contains_key(&p.id) {
            return Err(ProjectError::AlreadyExists);
        }
        rows.insert(p.id, p.clone());
        Ok(())
    }

    async fn get(&self, id: ProjectId) -> Result<Option<Project>, ProjectError> {
        Ok(self.rows.lock().unwrap().get(&id).cloned())
    }

    async fn update(&self, p: &Project) -> Result<Project, ProjectError> {
        let mut rows = self.rows.lock().unwrap();
        let slot = rows.get_mut(&p.id).ok_or(ProjectError::NotFound)?;
        if slot.version != p.version {
            return Err(ProjectError::Conflict);
        }
        *slot = Project { version: p.version + 1, ..p.clone() };
        Ok(slot.clone())
    }

    async fn delete(&self, id: ProjectId) -> Result<(), ProjectError> {
        self.rows.lock().unwrap().remove(&id);
        Ok(())
    }

    async fn list_by_owner(&self, owner_id: Uuid, page: PageRequest) -> Result<Page<Project>, ProjectError> {
        let mut mine: Vec<Project> =
            self.rows.lock().unwrap().values().filter(|p| p.owner_id == owner_id).cloned().collect();
        mine.sort_by_key(|p| std::cmp::Reverse((p.created_at, p.id.0)));
        let total = mine.len() as u64;
        let items = mine.into_iter().skip(page.offset() as usize).take(page.page_size as usize).collect();
        Ok(Page { items, total, request: page })
    }
}
