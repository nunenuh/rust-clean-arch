use std::sync::Arc;

use crate::modules::user::domain::{User, UserError, UserId, UserRepository};
use crate::shared::domain::Ctx;

/// The calling user's own account.
pub struct GetMe {
    users: Arc<dyn UserRepository>,
}

impl GetMe {
    pub fn new(users: Arc<dyn UserRepository>) -> Self {
        Self { users }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx) -> Result<User, UserError> {
        let id = ctx.user_id().ok_or(UserError::NotAllowed)?;
        self.users.get(UserId(id)).await?.ok_or(UserError::NotFound)
    }
}
