//! Tier: Rich. Accounts: register, "me", admin user management, and the `create-admin` command.
//! Every part is a folder (specs/architecture/tiers.md).

use std::sync::Arc;

use crate::shared::Deps;
use crate::shared::domain::Clock;

pub mod apiv1;
pub mod cli;
pub mod domain;
mod repositories;
mod services;
pub mod usecases;

/// Everything `user`'s inputs (and other modules) need, built once at startup.
#[derive(Clone)]
pub struct UserState {
    pub register: Arc<usecases::RegisterUser>,
    pub get_me: Arc<usecases::GetMe>,
    pub get_user: Arc<usecases::GetUser>,
    pub check_password: Arc<usecases::CheckPassword>,
    pub create_admin: Arc<usecases::CreateAdmin>,
    pub list: Arc<usecases::admin::ListUsers>,
    pub change_role: Arc<usecases::admin::ChangeRole>,
}

pub fn build(deps: &Deps) -> UserState {
    let users: Arc<dyn domain::UserRepository> = Arc::new(repositories::PsqlUserRepository::new(deps.psql.clone()));
    let hasher: Arc<dyn domain::PasswordHasher> = Arc::new(services::Argon2Hasher::default());
    build_with(users, hasher, deps.clock.clone())
}

/// Same as `build`, with outputs chosen by the caller (tests pass the in-memory repository and a fake hasher).
pub(crate) fn build_with(
    users: Arc<dyn domain::UserRepository>,
    hasher: Arc<dyn domain::PasswordHasher>,
    clock: Arc<dyn Clock>,
) -> UserState {
    use usecases::*;
    UserState {
        register: Arc::new(RegisterUser::new(users.clone(), hasher.clone(), clock.clone())),
        get_me: Arc::new(GetMe::new(users.clone())),
        get_user: Arc::new(GetUser::new(users.clone())),
        check_password: Arc::new(CheckPassword::new(users.clone(), hasher.clone())),
        create_admin: Arc::new(CreateAdmin::new(users.clone(), hasher, clock.clone())),
        list: Arc::new(admin::ListUsers::new(users.clone())),
        change_role: Arc::new(admin::ChangeRole::new(users, clock)),
    }
}

/// Unit tests
#[cfg(test)]
mod tests;
