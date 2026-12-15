use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::auth::domain::{AuthError, RefreshToken, RefreshTokenRepository, TokenHash};

/// In-memory repository, tests only (ADR 0017 In-memory repositories are for tests only).
#[derive(Default)]
pub(crate) struct MemoryRefreshTokenRepository {
    rows: Mutex<HashMap<Uuid, RefreshToken>>,
}

#[async_trait]
impl RefreshTokenRepository for MemoryRefreshTokenRepository {
    async fn insert(&self, t: &RefreshToken) -> Result<(), AuthError> {
        self.rows.lock().unwrap().insert(t.id, t.clone());
        Ok(())
    }

    async fn find_by_hash(&self, hash: &TokenHash) -> Result<Option<RefreshToken>, AuthError> {
        Ok(self.rows.lock().unwrap().values().find(|t| &t.token_hash == hash).cloned())
    }

    async fn rotate(&self, old: &RefreshToken, next: &RefreshToken, now: DateTime<Utc>) -> Result<bool, AuthError> {
        let mut rows = self.rows.lock().unwrap();
        match rows.get_mut(&old.id) {
            Some(t) if t.used_at.is_none() && t.revoked_at.is_none() => t.used_at = Some(now),
            _ => return Ok(false),
        }
        rows.insert(next.id, next.clone());
        Ok(true)
    }

    async fn delete_dead(&self, now: DateTime<Utc>, revoked_before: DateTime<Utc>) -> Result<u64, AuthError> {
        let mut rows = self.rows.lock().unwrap();
        let before = rows.len();
        rows.retain(|_, t| t.expires_at > now && t.revoked_at.is_none_or(|at| at >= revoked_before));
        Ok((before - rows.len()) as u64)
    }

    async fn revoke_family(&self, family_id: Uuid, now: DateTime<Utc>) -> Result<(), AuthError> {
        for t in self.rows.lock().unwrap().values_mut() {
            if t.family_id == family_id && t.revoked_at.is_none() {
                t.revoked_at = Some(now);
            }
        }
        Ok(())
    }
}
