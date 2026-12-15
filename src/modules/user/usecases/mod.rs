//! One file per user action (Rich tier). Shared parts of flows live in `steps/`.

pub mod admin;
mod check_password;
mod create_admin;
mod get_me;
mod get_user;
mod register;
mod send_welcome_email;
mod steps;

pub use check_password::{CheckPassword, CheckPasswordInput};
pub use create_admin::{CreateAdmin, CreateAdminInput};
pub use get_me::GetMe;
pub use get_user::GetUser;
pub use register::{RegisterInput, RegisterUser};
pub use send_welcome_email::SendWelcomeEmail;
