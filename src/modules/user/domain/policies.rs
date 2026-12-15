use super::{User, UserError};
use crate::shared::domain::Ctx;

/// Only admins (and the app itself: CLI, jobs) manage other users.
pub fn can_manage_users(ctx: &Ctx) -> Result<(), UserError> {
    if ctx.is_admin() { Ok(()) } else { Err(UserError::NotAllowed) }
}

/// An admin may change anyone's role except their own, so the last admin can't lock everyone out by accident.
pub fn can_change_role(ctx: &Ctx, target: &User) -> Result<(), UserError> {
    can_manage_users(ctx)?;
    if ctx.user_id() == Some(target.id.0) { Err(UserError::CannotChangeOwnRole) } else { Ok(()) }
}
