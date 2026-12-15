//! Builds everything once at startup: one line per module (ADR 0013 Each module builds itself).

use std::sync::Arc;

use anyhow::Context;
use axum::extract::FromRef;
use secrecy::ExposeSecret;

use crate::dbase;
use crate::modules::{auth, health, project, todo, user};
use crate::platform::Config;
use crate::shared::Deps;
use crate::shared::domain::TokenVerifier;
use crate::shared::services::{JwtHs256, SystemClock};

/// axum's shared state. Handlers take only their module's part (`State<TodoState>`), via `FromRef`.
#[derive(Clone, FromRef)]
pub struct AppState {
    pub auth: auth::AuthState,
    pub health: health::HealthState,
    pub project: project::ProjectState,
    pub todo: todo::TodoState,
    pub user: user::UserState,
    // new-module: state
    pub token_verifier: Arc<dyn TokenVerifier>,
}

/// Connect outputs shared by modules.
pub async fn deps(config: Config) -> anyhow::Result<Deps> {
    let psql = dbase::psql::connect(config.psql_url.expose_secret()).await.context("connect to Postgres")?;
    let jwt = Arc::new(JwtHs256::new(&config.jwt.secret).context("JWT secret")?);
    Ok(Deps {
        token_verifier: jwt.clone(),
        access_tokens: jwt,
        clock: Arc::new(SystemClock),
        config: Arc::new(config),
        psql,
    })
}

/// Build every module.
pub fn build(deps: &Deps) -> AppState {
    let project = project::build(deps);
    let user = user::build(deps);
    AppState {
        auth: auth::build(deps, &user),
        health: health::build(deps),
        todo: todo::build(deps, &project),
        user,
        project,
        // new-module: build
        token_verifier: deps.token_verifier.clone(),
    }
}
