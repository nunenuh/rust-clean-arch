//! Tier: Rich. Accounts: register, "me", admin user management, and the `create-admin` command.
//! Every part is a folder (specs/architecture/tiers.md).

use std::sync::Arc;

use crate::shared::Deps;
use crate::shared::domain::Clock;

pub mod apiv1;
pub mod cli;
pub mod domain;
pub mod jobs;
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
    pub send_welcome_email: Arc<usecases::SendWelcomeEmail>,
}

pub fn build(deps: &Deps) -> UserState {
    let users: Arc<dyn domain::UserRepository> = Arc::new(repositories::PsqlUserRepository::new(deps.psql.clone()));
    let hasher: Arc<dyn domain::PasswordHasher> = Arc::new(services::Argon2Hasher::default());
    build_with(users, hasher, mailer(&deps.config.mail), deps.clock.clone())
}

/// SMTP when `MAIL__SMTP_URL` is set; otherwise mail is only logged (local dev, CI).
fn mailer(config: &crate::platform::config::MailConfig) -> Arc<dyn domain::Mailer> {
    match &config.smtp_url {
        // Bad mail settings stop the app at start-up, not at the first sign-up.
        Some(url) => Arc::new(services::SmtpMailer::new(url, &config.from).expect("MAIL__SMTP_URL / MAIL__FROM")),
        None => Arc::new(services::LogMailer),
    }
}

/// Same as `build`, with outputs chosen by the caller (tests pass the in-memory repository and a fake hasher).
pub(crate) fn build_with(
    users: Arc<dyn domain::UserRepository>,
    hasher: Arc<dyn domain::PasswordHasher>,
    mailer: Arc<dyn domain::Mailer>,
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
        change_role: Arc::new(admin::ChangeRole::new(users.clone(), clock)),
        send_welcome_email: Arc::new(SendWelcomeEmail::new(users, mailer)),
    }
}

/// Unit tests
#[cfg(test)]
mod tests;
