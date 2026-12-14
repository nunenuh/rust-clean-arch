use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use uuid::Uuid;

use crate::modules::todo::domain::{Todo, TodoError, TodoId, TodoRepository};
use crate::shared::domain::{Page, PageRequest};

/// In-memory repository, tests only (ADR 0017 In-memory repositories are for tests only).
#[derive(Default)]
pub(crate) struct MemoryTodoRepository {
    rows: Mutex<HashMap<TodoId, Todo>>,
}

#[async_trait]
impl TodoRepository for MemoryTodoRepository {
    async fn insert(&self, t: &Todo) -> Result<(), TodoError> {
        self.rows.lock().unwrap().insert(t.id, t.clone());
        Ok(())
    }

    async fn get(&self, id: TodoId) -> Result<Option<Todo>, TodoError> {
        Ok(self.rows.lock().unwrap().get(&id).cloned())
    }

    async fn update(&self, t: &Todo) -> Result<Todo, TodoError> {
        let mut rows = self.rows.lock().unwrap();
        let slot = rows.get_mut(&t.id).ok_or(TodoError::NotFound)?;
        if slot.version != t.version {
            return Err(TodoError::Conflict);
        }
        *slot = Todo { version: t.version + 1, ..t.clone() };
        Ok(slot.clone())
    }

    async fn delete(&self, id: TodoId) -> Result<(), TodoError> {
        self.rows.lock().unwrap().remove(&id);
        Ok(())
    }

    async fn list_by_project(&self, project_id: Uuid, page: PageRequest) -> Result<Page<Todo>, TodoError> {
        let mut items: Vec<Todo> =
            self.rows.lock().unwrap().values().filter(|t| t.project_id == project_id).cloned().collect();
        items.sort_by_key(|t| (t.created_at, t.id.0));
        let total = items.len() as u64;
        let items = items.into_iter().skip(page.offset() as usize).take(page.page_size as usize).collect();
        Ok(Page { items, total, request: page })
    }
}
