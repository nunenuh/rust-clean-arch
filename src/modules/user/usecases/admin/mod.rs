//! Usecases only admins may run.

mod change_role;
mod list_users;

pub use change_role::{ChangeRole, ChangeRoleInput};
pub use list_users::ListUsers;
