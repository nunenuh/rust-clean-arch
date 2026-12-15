use crate::modules::user::domain::{UserError, UserId, UserRepository, can_manage_users};
use crate::shared::domain::{Ctx, Role};

/// The token must say admin, and so must the stored account: a demoted admin's token keeps
/// its old role until it expires, and must not keep admin rights for that long.
pub(in crate::modules::user::usecases) async fn require_admin(
    users: &dyn UserRepository,
    ctx: &Ctx,
) -> Result<(), UserError> {
    can_manage_users(ctx)?;
    let Some(id) = ctx.user_id() else { return Ok(()) }; // System (CLI, jobs)
    match users.get(UserId(id)).await? {
        Some(user) if user.role == Role::Admin => Ok(()),
        _ => Err(UserError::NotAllowed),
    }
}
