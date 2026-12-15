use async_trait::async_trait;

use super::{Email, Password, PasswordHash, User, UserError, UserId, UserMessage};
use crate::shared::domain::{Page, PageRequest};

#[async_trait]
pub trait UserRepository: Send + Sync {
    /// Saves the user and `messages` together, or neither.
    /// `EmailTaken` if another user already has this email (checked by the store, so races are safe).
    async fn insert(&self, user: &User, messages: &[UserMessage]) -> Result<(), UserError>;
    async fn get(&self, id: UserId) -> Result<Option<User>, UserError>;
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, UserError>;
    /// Saves only if the stored row is still at `user.version`; returns it with the new version.
    /// Missing row: `NotFound`. Changed since it was read: `Conflict`.
    async fn update(&self, user: &User) -> Result<User, UserError>;
    /// Newest first (ties broken by id).
    async fn list(&self, page: PageRequest) -> Result<Page<User>, UserError>;
}

/// Slow on purpose (Argon2); implementations must not block the async runtime.
#[async_trait]
pub trait PasswordHasher: Send + Sync {
    async fn hash(&self, password: &Password) -> Result<PasswordHash, UserError>;
    /// `Ok(false)` for a wrong password. Takes `&str` because a login attempt need not meet today's password rules.
    async fn verify(&self, password: &str, hash: &PasswordHash) -> Result<bool, UserError>;
}

/// Sends email. Network service: called only after commit, from a job (never inside phase 5).
#[async_trait]
pub trait Mailer: Send + Sync {
    async fn send(&self, to: &Email, subject: &str, body: &str) -> Result<(), UserError>;
}
