use std::sync::Arc;

use super::steps::add_user;
use crate::modules::user::domain::{PasswordHasher, User, UserError, UserRepository, can_manage_users};
use crate::shared::domain::{Clock, Ctx, Role};

pub struct CreateAdminInput {
    pub email: String,
    pub password: String,
}

/// Creates an admin. Called by the `create-admin` command (as `System`) to make the first admin.
pub struct CreateAdmin {
    users: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
    clock: Arc<dyn Clock>,
}

impl CreateAdmin {
    pub fn new(users: Arc<dyn UserRepository>, hasher: Arc<dyn PasswordHasher>, clock: Arc<dyn Clock>) -> Self {
        Self { users, hasher, clock }
    }

    #[tracing::instrument(skip(self, input), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, input: CreateAdminInput) -> Result<User, UserError> {
        can_manage_users(ctx)?;
        add_user(&*self.users, &*self.hasher, &*self.clock, &input.email, &input.password, Role::Admin).await
    }
}
