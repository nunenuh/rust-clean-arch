use std::sync::Arc;

use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash as Phc, PasswordHasher as _, PasswordVerifier as _, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use async_trait::async_trait;
use tokio::sync::Semaphore;

use crate::modules::user::domain::{Password, PasswordHash, PasswordHasher, UserError};

/// Argon2id on the blocking thread pool, because one hash takes tens of milliseconds on purpose.
///
/// At most one hash per CPU core runs at a time. Each takes 19 MiB, so without the cap a burst of
/// sign-ups could take gigabytes of memory.
pub struct Argon2Hasher {
    params: Params,
    permits: Arc<Semaphore>,
}

impl Default for Argon2Hasher {
    /// The argon2 crate's defaults: 19 MiB, 2 passes, 1 lane (OWASP's minimum for Argon2id).
    fn default() -> Self {
        let cores = std::thread::available_parallelism().map_or(2, std::num::NonZero::get);
        Self { params: Params::default(), permits: Arc::new(Semaphore::new(cores)) }
    }
}

impl Argon2Hasher {
    fn argon2(&self) -> Argon2<'static> {
        Argon2::new(Algorithm::Argon2id, Version::V0x13, self.params.clone())
    }
}

#[async_trait]
impl PasswordHasher for Argon2Hasher {
    async fn hash(&self, password: &Password) -> Result<PasswordHash, UserError> {
        let _permit = self.permits.acquire().await.map_err(|e| failed("hash permit", e))?;
        let password = password.clone();
        let argon2 = self.argon2();
        let phc = tokio::task::spawn_blocking(move || {
            let salt = SaltString::generate(&mut OsRng);
            argon2.hash_password(password.as_str().as_bytes(), &salt).map(|h| h.to_string())
        })
        .await
        .map_err(|e| failed("hash task", e))?
        .map_err(|e| failed("hash", e))?;
        Ok(PasswordHash::new(phc))
    }

    async fn verify(&self, password: &str, hash: &PasswordHash) -> Result<bool, UserError> {
        let _permit = self.permits.acquire().await.map_err(|e| failed("verify permit", e))?;
        let password = password.to_owned();
        let phc = hash.as_str().to_owned();
        let argon2 = self.argon2();
        tokio::task::spawn_blocking(move || {
            let parsed = Phc::new(&phc).map_err(|e| failed("stored hash", e))?;
            // The stored hash carries its own cost settings, so old hashes still verify after a change.
            match argon2.verify_password(password.as_bytes(), &parsed) {
                Ok(()) => Ok(true),
                Err(argon2::password_hash::Error::Password) => Ok(false),
                Err(e) => Err(failed("verify", e)),
            }
        })
        .await
        .map_err(|e| failed("verify task", e))?
    }
}

fn failed(what: &str, e: impl std::fmt::Display) -> UserError {
    tracing::error!(error = %e, "argon2 {what} failed");
    UserError::Unavailable
}
