use std::fmt;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::values::{Email, PasswordHash};
use crate::shared::domain::Role;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(pub Uuid);

impl UserId {
    pub fn generate() -> Self {
        Self(Uuid::now_v7())
    }
}

impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: UserId,
    pub email: Email,
    pub password_hash: PasswordHash,
    pub role: Role,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// The stored version this entity was read at (1 on create). See specs/data/dbase.md, Concurrent edits.
    pub version: i32,
}

impl User {
    pub fn new(email: Email, password_hash: PasswordHash, role: Role, now: DateTime<Utc>) -> Self {
        Self { id: UserId::generate(), email, password_hash, role, created_at: now, updated_at: now, version: 1 }
    }

    pub fn change_role(&mut self, role: Role, now: DateTime<Utc>) {
        self.role = role;
        self.updated_at = now;
    }
}
