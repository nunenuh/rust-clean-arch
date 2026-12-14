use std::sync::Arc;

use axum::extract::FromRef;
use sea_orm::DatabaseConnection;
use secrecy::SecretString;

use crate::platform::Config;
use crate::platform::config::{HttpConfig, JwtConfig, LogConfig};
use crate::shared::Deps;
use crate::shared::services::{JwtHs256, SystemClock};
use crate::startup::{self, AppState};

fn deps() -> Deps {
    let config = Config {
        psql_url: SecretString::from("postgres://unused"),
        jwt: JwtConfig { secret: SecretString::from("startup-test-key-0123456789abcdefgh"), access_ttl_minutes: 15 },
        http: HttpConfig::default(),
        log: LogConfig::default(),
    };
    Deps {
        token_verifier: Arc::new(JwtHs256::new(&config.jwt.secret).unwrap()),
        clock: Arc::new(SystemClock),
        config: Arc::new(config),
        // Building never touches the database; only requests do.
        psql: DatabaseConnection::default(),
    }
}

#[test]
fn builds_every_module_and_exposes_sub_states() {
    let state: AppState = startup::build(&deps());
    let _todo = crate::modules::todo::TodoState::from_ref(&state);
    let _project = crate::modules::project::ProjectState::from_ref(&state);
    let _health = crate::modules::health::HealthState::from_ref(&state);
}
