use std::sync::Arc;

use crate::modules::user::domain::{User, UserError, UserRepository, can_manage_users};
use crate::shared::domain::{Ctx, Page, PageRequest};

pub struct ListUsers {
    users: Arc<dyn UserRepository>,
}

impl ListUsers {
    pub fn new(users: Arc<dyn UserRepository>) -> Self {
        Self { users }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id))]
    pub async fn execute(&self, ctx: &Ctx, page: PageRequest) -> Result<Page<User>, UserError> {
        can_manage_users(ctx)?;
        self.users.list(page).await
    }
}
