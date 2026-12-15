use std::sync::Arc;

use tokio::sync::OnceCell;

use crate::modules::user::domain::{Email, Password, PasswordHash, PasswordHasher, User, UserError, UserRepository};
use crate::shared::domain::Ctx;

pub struct CheckPasswordInput {
    pub email: String,
    pub password: String,
}

/// Public API for `auth`'s login: the user if the password matches, else `InvalidCredentials`.
///
/// Unknown email, malformed email and wrong password give the same error after the same work
/// (one Argon2 verify), so neither the answer nor its timing reveals which emails exist.
pub struct CheckPassword {
    users: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
    /// Hash verified against when there is no user, made once on first use.
    decoy: OnceCell<PasswordHash>,
}

impl CheckPassword {
    pub fn new(users: Arc<dyn UserRepository>, hasher: Arc<dyn PasswordHasher>) -> Self {
        Self { users, hasher, decoy: OnceCell::new() }
    }

    #[tracing::instrument(skip(self, input), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, input: CheckPasswordInput) -> Result<User, UserError> {
        // 2. load
        let user = match Email::parse(&input.email) {
            Ok(email) => self.users.find_by_email(&email).await?,
            Err(_) => None,
        };
        // 4. compute: always one verify
        let hash = match &user {
            Some(u) => u.password_hash.clone(),
            None => self.decoy().await?.clone(),
        };
        let matches = self.hasher.verify(&input.password, &hash).await?;
        // 3. decide
        match user {
            Some(u) if matches => Ok(u),
            _ => Err(UserError::InvalidCredentials),
        }
    }

    async fn decoy(&self) -> Result<&PasswordHash, UserError> {
        self.decoy
            .get_or_try_init(|| async {
                let decoy = Password::parse("decoy-password-never-matches").expect("valid length");
                self.hasher.hash(&decoy).await
            })
            .await
    }
}
