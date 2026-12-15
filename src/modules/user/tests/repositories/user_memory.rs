use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;

use crate::modules::user::domain::{Email, User, UserError, UserId, UserMessage, UserRepository};
use crate::shared::domain::{Page, PageRequest};

/// In-memory repository, tests only (ADR 0017 In-memory repositories are for tests only).
#[derive(Default)]
pub(crate) struct MemoryUserRepository {
    rows: Mutex<HashMap<UserId, User>>,
    /// The outbox: messages saved with each insert, oldest first.
    pub(crate) messages: Mutex<Vec<UserMessage>>,
}

#[async_trait]
impl UserRepository for MemoryUserRepository {
    async fn insert(&self, u: &User, messages: &[UserMessage]) -> Result<(), UserError> {
        let mut rows = self.rows.lock().unwrap();
        if rows.values().any(|r| r.email == u.email) {
            return Err(UserError::EmailTaken);
        }
        rows.insert(u.id, u.clone());
        self.messages.lock().unwrap().extend_from_slice(messages);
        Ok(())
    }

    async fn get(&self, id: UserId) -> Result<Option<User>, UserError> {
        Ok(self.rows.lock().unwrap().get(&id).cloned())
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, UserError> {
        Ok(self.rows.lock().unwrap().values().find(|u| &u.email == email).cloned())
    }

    async fn update(&self, u: &User) -> Result<User, UserError> {
        let mut rows = self.rows.lock().unwrap();
        if rows.values().any(|r| r.id != u.id && r.email == u.email) {
            return Err(UserError::EmailTaken);
        }
        let slot = rows.get_mut(&u.id).ok_or(UserError::NotFound)?;
        if slot.version != u.version {
            return Err(UserError::Conflict);
        }
        *slot = User { version: u.version + 1, ..u.clone() };
        Ok(slot.clone())
    }

    async fn list(&self, page: PageRequest) -> Result<Page<User>, UserError> {
        let mut all: Vec<User> = self.rows.lock().unwrap().values().cloned().collect();
        all.sort_by_key(|u| std::cmp::Reverse((u.created_at, u.id.0)));
        let total = all.len() as u64;
        let items = all.into_iter().skip(page.offset() as usize).take(page.page_size as usize).collect();
        Ok(Page { items, total, request: page })
    }
}
