use std::sync::Arc;

use super::steps::add_user;
use crate::modules::user::domain::{PasswordHasher, User, UserError, UserRepository};
use crate::shared::domain::{Clock, Ctx, Role};

pub struct RegisterInput {
    pub email: String,
    pub password: String,
}

/// Anyone may sign up. New users are always members.
pub struct RegisterUser {
    users: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
    clock: Arc<dyn Clock>,
}

impl RegisterUser {
    pub fn new(users: Arc<dyn UserRepository>, hasher: Arc<dyn PasswordHasher>, clock: Arc<dyn Clock>) -> Self {
        Self { users, hasher, clock }
    }

    #[tracing::instrument(skip(self, input), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, input: RegisterInput) -> Result<User, UserError> {
        add_user(&*self.users, &*self.hasher, &*self.clock, &input.email, &input.password, Role::Member).await
    }
}
