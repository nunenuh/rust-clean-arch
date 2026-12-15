//! Tier: Standard. Sessions: login, refresh (rotating refresh tokens), logout.
//! Needs `user` only through its own `UserDirectory` trait (ADR 0006 Calls between modules).

use std::sync::Arc;

use chrono::Duration;

use crate::modules::user::UserState;
use crate::shared::Deps;
use crate::shared::domain::Clock;

pub mod apiv1;
pub mod domain;
pub mod jobs;
mod repositories;
mod services;
pub mod usecases;

#[derive(Clone)]
pub struct AuthState {
    pub login: Arc<usecases::Login>,
    pub refresh: Arc<usecases::Refresh>,
    pub logout: Arc<usecases::Logout>,
    pub purge: Arc<usecases::PurgeDeadTokens>,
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
    let rules = domain::SessionRules {
        refresh_ttl: Duration::days(jwt.refresh_ttl_days),
        session_max_age: Duration::days(jwt.session_max_days),
    };
    build_with(outputs, deps.clock.clone(), rules)
}

/// Everything `auth` calls out to.
pub(crate) struct Outputs {
    pub users: Arc<dyn domain::UserDirectory>,
    pub tokens: Arc<dyn domain::RefreshTokenRepository>,
    pub access: Arc<dyn domain::AccessTokenIssuer>,
    pub secrets: Arc<dyn domain::SecretGenerator>,
}

/// Same as `build`, with outputs chosen by the caller (tests use fakes).
pub(crate) fn build_with(out: Outputs, clock: Arc<dyn Clock>, rules: domain::SessionRules) -> AuthState {
    use usecases::*;
    let Outputs { users, tokens, access, secrets } = out;
    AuthState {
        login: Arc::new(Login::new(
            users.clone(),
            tokens.clone(),
            access.clone(),
            secrets.clone(),
            clock.clone(),
            rules,
        )),
        refresh: Arc::new(Refresh::new(users, tokens.clone(), access, secrets.clone(), clock.clone(), rules)),
        logout: Arc::new(Logout::new(tokens.clone(), secrets, clock.clone())),
        purge: Arc::new(PurgeDeadTokens::new(tokens, clock)),
    }
}

/// Unit tests
#[cfg(test)]
mod tests;
