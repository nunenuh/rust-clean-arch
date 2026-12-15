//! Types, rules and output traits of `user`. No IO, no framework imports.

mod entity;
mod errors;
mod policies;
mod traits;
mod values;

pub use entity::{User, UserId};
pub use errors::UserError;
pub use policies::{can_change_role, can_manage_users};
pub use traits::{PasswordHasher, UserRepository};
pub use values::{Email, Password, PasswordHash};
