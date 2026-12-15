//! Tier: Standard. Sessions: login, refresh (rotating refresh tokens), logout.
//! Needs `user` only through its own `UserDirectory` trait (ADR 0006 Calls between modules).

use std::sync::Arc;

use chrono::Duration;

use crate::modules::user::UserState;
use crate::shared::Deps;
use crate::shared::domain::Clock;

pub mod apiv1;
pub mod domain;
mod repositories;
mod services;
pub mod usecases;

#[derive(Clone)]
pub struct AuthState {
    pub login: Arc<usecases::Login>,
    pub refresh: Arc<usecases::Refresh>,
    pub logout: Arc<usecases::Logout>,
}

pub fn build(deps: &Deps, user: &UserState) -> AuthState {
    let jwt = &deps.config.jwt;
    let outputs = Outputs {
        users: Arc::new(services::UserDirectoryAdapter::new(user.check_password.clone(), user.get_user.clone())),
        tokens: Arc::new(repositories::PsqlRefreshTokenRepository::new(deps.psql.clone())),
        access: Arc::new(services::JwtAccessTokens::new(
            deps.access_tokens.clone(),
            Duration::minutes(jwt.access_ttl_minutes),
        )),
        secrets: Arc::new(services::RandomSecrets),
    };
    build_with(outputs, deps.clock.clone(), Duration::days(jwt.refresh_ttl_days))
}

/// Everything `auth` calls out to.
pub(crate) struct Outputs {
    pub users: Arc<dyn domain::UserDirectory>,
    pub tokens: Arc<dyn domain::RefreshTokenRepository>,
    pub access: Arc<dyn domain::AccessTokenIssuer>,
    pub secrets: Arc<dyn domain::SecretGenerator>,
}

/// Same as `build`, with outputs chosen by the caller (tests use fakes).
pub(crate) fn build_with(out: Outputs, clock: Arc<dyn Clock>, refresh_ttl: Duration) -> AuthState {
    let sessions = usecases::Sessions {
        tokens: out.tokens.clone(),
        access: out.access,
        secrets: out.secrets.clone(),
        clock: clock.clone(),
        refresh_ttl,
    };
    AuthState {
        login: Arc::new(usecases::Login::new(out.users.clone(), sessions.clone())),
        refresh: Arc::new(usecases::Refresh::new(out.users, sessions)),
        logout: Arc::new(usecases::Logout::new(out.tokens, out.secrets, clock)),
    }
}

/// Unit tests
#[cfg(test)]
mod tests;
