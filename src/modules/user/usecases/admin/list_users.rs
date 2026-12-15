use std::sync::Arc;

use crate::modules::user::domain::{User, UserError, UserRepository};
use crate::modules::user::usecases::steps::require_admin;
use crate::shared::domain::{Ctx, Page, PageRequest};

pub struct ListUsers {
    users: Arc<dyn UserRepository>,
}

impl ListUsers {
    pub fn new(users: Arc<dyn UserRepository>) -> Self {
        Self { users }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, page: PageRequest) -> Result<Page<User>, UserError> {
        require_admin(&*self.users, ctx).await?;
        self.users.list(page).await
    }
}
