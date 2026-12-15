use std::sync::Arc;

use crate::modules::user::domain::{User, UserError, UserId, UserRepository, can_change_role, can_manage_users};
use crate::shared::domain::{Clock, Ctx, Role};

pub struct ChangeRoleInput {
    pub id: UserId,
    pub role: Role,
}

/// The new role shows in the user's next access token (old tokens keep the old role until they expire).
pub struct ChangeRole {
    users: Arc<dyn UserRepository>,
    clock: Arc<dyn Clock>,
}

impl ChangeRole {
    pub fn new(users: Arc<dyn UserRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { users, clock }
    }

    #[tracing::instrument(skip(self, input), fields(request_id = %ctx.request_id))]
    pub async fn execute(&self, ctx: &Ctx, input: ChangeRoleInput) -> Result<User, UserError> {
        // Check before loading, so members can't learn which ids exist.
        can_manage_users(ctx)?;
        let mut user = self.users.get(input.id).await?.ok_or(UserError::NotFound)?;
        can_change_role(ctx, &user)?;
        user.change_role(input.role, self.clock.now());
        self.users.update(&user).await
    }
}
