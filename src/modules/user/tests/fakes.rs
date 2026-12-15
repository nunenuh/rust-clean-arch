use std::sync::Arc;

use async_trait::async_trait;

use super::repositories::user_memory::MemoryUserRepository;
use crate::modules::user::domain::{Password, PasswordHash, PasswordHasher, UserError};
use crate::modules::user::{UserState, build_with};
use crate::shared::tests::fakes::FixedClock;

/// Instant, readable "hash". The real `Argon2Hasher` has its own test.
pub(crate) struct FakeHasher;

#[async_trait]
impl PasswordHasher for FakeHasher {
    async fn hash(&self, password: &Password) -> Result<PasswordHash, UserError> {
        Ok(PasswordHash::new(format!("fake${}", password.as_str())))
    }

    async fn verify(&self, password: &str, hash: &PasswordHash) -> Result<bool, UserError> {
        Ok(hash.as_str() == format!("fake${password}"))
    }
}

/// The whole module, wired as in production but with in-memory storage.
pub(crate) fn state() -> UserState {
    build_with(Arc::new(MemoryUserRepository::default()), Arc::new(FakeHasher), Arc::new(FixedClock::at(2026, 1, 1)))
}
