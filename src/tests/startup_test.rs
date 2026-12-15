use std::sync::Arc;

use axum::extract::FromRef;
use sea_orm::DatabaseConnection;
use secrecy::SecretString;

use crate::platform::Config;
use crate::platform::config::{HttpConfig, JwtConfig, LogConfig, MailConfig, RateLimitConfig, WorkerConfig};
use crate::shared::Deps;
use crate::shared::services::{JwtHs256, SystemClock};
use crate::startup::{self, AppState};

fn deps() -> Deps {
    let config = Config {
        psql_url: SecretString::from("postgres://unused"),
        jwt: JwtConfig {
            secret: SecretString::from("startup-test-key-0123456789abcdefgh"),
            access_ttl_minutes: 15,
            refresh_ttl_days: 30,
            session_max_days: 90,
        },
        http: HttpConfig::default(),
        log: LogConfig::default(),
        rate_limit: RateLimitConfig::default(),
        mail: MailConfig::default(),
        worker: WorkerConfig::default(),
    };
    let jwt = Arc::new(JwtHs256::new(&config.jwt.secret).unwrap());
    Deps {
        token_verifier: jwt.clone(),
        access_tokens: jwt,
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
    let _user = crate::modules::user::UserState::from_ref(&state);
    let _auth = crate::modules::auth::AuthState::from_ref(&state);
}
