use std::sync::Arc;

use crate::modules::user::domain::{User, UserError, UserId, UserRepository, can_manage_users};
use crate::shared::domain::Ctx;

/// Public API for other modules (e.g. `auth` reading the current role on refresh).
/// The user themself, an admin or the app (`System`) may read an account.
pub struct GetUser {
    users: Arc<dyn UserRepository>,
}

impl GetUser {
    pub fn new(users: Arc<dyn UserRepository>) -> Self {
        Self { users }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, id: UserId) -> Result<User, UserError> {
        if ctx.user_id() != Some(id.0) {
            can_manage_users(ctx).map_err(|_| UserError::NotFound)?;
        }
        self.users.get(id).await?.ok_or(UserError::NotFound)
    }
}
