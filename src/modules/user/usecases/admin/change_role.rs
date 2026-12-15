use std::sync::Arc;

use crate::modules::user::domain::{User, UserError, UserId, UserRepository, can_change_role};
use crate::modules::user::usecases::steps::require_admin;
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

    #[tracing::instrument(skip(self, input), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, input: ChangeRoleInput) -> Result<User, UserError> {
        // 2. check: before loading the target, so members can't learn which ids exist
        require_admin(&*self.users, ctx).await?;
        let mut user = self.users.get(input.id).await?.ok_or(UserError::NotFound)?;
        // 3. decide
        can_change_role(ctx, &user)?;
        if user.role == input.role {
            return Ok(user); // nothing to change: no write, no version bump
        }
        user.change_role(input.role, self.clock.now());
        // 5. write
        self.users.update(&user).await
    }
}
