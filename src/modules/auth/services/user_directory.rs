use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::modules::auth::domain::{Account, AuthError, UserDirectory};
use crate::modules::user::domain::{UserError, UserId};
use crate::modules::user::usecases::{CheckPassword, CheckPasswordInput, GetUser};
use crate::shared::domain::{Actor, Ctx};

/// Implements `auth`'s `UserDirectory` with `user`'s public usecases.
pub struct UserDirectoryAdapter {
    check_password: Arc<CheckPassword>,
    get_user: Arc<GetUser>,
}

impl UserDirectoryAdapter {
    pub fn new(check_password: Arc<CheckPassword>, get_user: Arc<GetUser>) -> Self {
        Self { check_password, get_user }
    }
}

#[async_trait]
impl UserDirectory for UserDirectoryAdapter {
    async fn check_password(&self, ctx: &Ctx, email: &str, password: &str) -> Result<Account, AuthError> {
        let input = CheckPasswordInput { email: email.to_owned(), password: password.to_owned() };
        match self.check_password.execute(ctx, input).await {
            Ok(u) => Ok(Account { id: u.id.0, role: u.role }),
            Err(UserError::InvalidCredentials) => Err(AuthError::InvalidCredentials),
            Err(e) => Err(unexpected(e)),
        }
    }

    async fn get(&self, ctx: &Ctx, id: Uuid) -> Result<Option<Account>, AuthError> {
        // The caller has no access token yet; the refresh token is the proof. The app reads the
        // account on its behalf, keeping the request id so logs still join up.
        let app = Ctx::new(Actor::System, ctx.request_id.clone());
        match self.get_user.execute(&app, UserId(id)).await {
            Ok(u) => Ok(Some(Account { id: u.id.0, role: u.role })),
            Err(UserError::NotFound) => Ok(None),
            Err(e) => Err(unexpected(e)),
        }
    }
}

/// Anything else from `user` is a bug or an outage, never something to show the client.
fn unexpected(e: UserError) -> AuthError {
    if e != UserError::Unavailable {
        tracing::error!(error = %e, "unexpected user error in auth");
    }
    AuthError::Unavailable
}
