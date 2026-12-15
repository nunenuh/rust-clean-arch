//! Spawns the real app on a fresh, migrated database. Needs `TEST_PSQL_URL`; tests skip without it.

#![allow(dead_code)]

use std::collections::HashMap;
use std::net::SocketAddr;

use app::platform::Config;
use app::shared::domain::Role;
use app::shared::services::JwtHs256;
use axum::Extension;
use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode, header};
use chrono::{Duration, Utc};
use http_body_util::BodyExt;
use migration::MigratorTrait;
use sea_orm::{ConnectionTrait, Database};
use secrecy::SecretString;
use serde_json::Value;
use tower::ServiceExt;
use uuid::Uuid;

const JWT_SECRET: &str = "integration-test-key-0123456789abcdefgh";

pub struct TestApp {
    router: Router,
    config: Config,
    admin_url: String,
    db_name: String,
    dropped: bool,
}

impl TestApp {
    pub async fn spawn() -> Option<Self> {
        Self::spawn_with(&[]).await
    }

    /// Same, with extra env settings, e.g. `[("RATE_LIMIT__BURST", "3")]`.
    pub async fn spawn_with(extra: &[(&str, &str)]) -> Option<Self> {
        let Ok(base) = std::env::var("TEST_PSQL_URL") else {
            eprintln!("skipped: set TEST_PSQL_URL to run integration tests");
            return None;
        };
        let db_name = format!("it_{}", Uuid::now_v7().simple());
        let admin = Database::connect(&base).await.expect("connect TEST_PSQL_URL");
        admin.execute_unprepared(&format!("CREATE DATABASE {db_name}")).await.unwrap();
        let url = format!("{}/{db_name}", base.rsplit_once('/').unwrap().0);
        let db = Database::connect(&url).await.unwrap();
        migration::psql::Migrator::up(&db, None).await.unwrap();
        db.close().await.unwrap();

        let env: HashMap<String, String> = [("PSQL_URL", url.as_str()), ("JWT__SECRET", JWT_SECRET)]
            .iter()
            .chain(extra)
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect();
        let config = Config::from_source(config::Environment::default().separator("__").source(Some(env))).unwrap();
        // `serve` gets the client IP from the socket; tests have no socket, so give every request one.
        let router = app::build_app(config.clone())
            .await
            .unwrap()
            .layer(Extension(ConnectInfo(SocketAddr::from(([10, 0, 0, 1], 4000)))));
        Some(Self { router, config, admin_url: base, db_name, dropped: false })
    }

    /// A valid access token for a new member user.
    pub fn token_for_new_user(&self) -> String {
        self.token_for(Uuid::now_v7(), Role::Member)
    }

    /// A valid access token for a given user id and role.
    pub fn token_for(&self, user_id: Uuid, role: Role) -> String {
        let jwt = JwtHs256::new(&SecretString::from(JWT_SECRET)).unwrap();
        jwt.issue(user_id, role, Utc::now(), Duration::minutes(15)).unwrap()
    }

    /// Creates a stored admin (as the `create-admin` command does) and returns their token.
    pub async fn admin_token(&self) -> String {
        use app::modules::user::usecases::CreateAdminInput;
        use app::shared::domain::Ctx;
        let deps = app::startup::deps(self.config.clone()).await.unwrap();
        let state = app::startup::build(&deps);
        let email = format!("admin-{}@x.io", Uuid::now_v7().simple());
        let input = CreateAdminInput { email, password: "long-enough".into() };
        let admin = state.user.create_admin.execute(&Ctx::system(), input).await.unwrap();
        deps.psql.close().await.unwrap();
        self.token_for(admin.id.0, Role::Admin)
    }

    /// Runs `app worker` until the outbox is empty; returns how many messages it handled.
    pub async fn run_worker(&self) -> usize {
        let deps = app::startup::deps(self.config.clone()).await.unwrap();
        let state = app::startup::build(&deps);
        let queue = std::sync::Arc::new(app::worker::PsqlQueue::new(deps.psql.clone()));
        let worker = app::worker::Worker::new(queue, app::worker::registry(&state), deps.clock.clone(), 10);
        let mut total = 0;
        loop {
            let n = worker.run_once().await.unwrap();
            if n == 0 {
                break;
            }
            total += n;
        }
        deps.psql.close().await.unwrap();
        total
    }

    /// Send a hand-built request; for checks on headers.
    pub async fn send(&self, req: Request<Body>) -> axum::response::Response {
        self.router.clone().oneshot(req).await.unwrap()
    }

    pub async fn call(&self, method: &str, uri: &str, token: Option<&str>, body: Option<Value>) -> (StatusCode, Value) {
        let mut req = Request::builder().method(method).uri(uri);
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        let req = match body {
            Some(b) => req.header(header::CONTENT_TYPE, "application/json").body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap();
        let res = self.router.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json = if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap() };
        (status, json)
    }

    pub async fn cleanup(mut self) {
        let admin = Database::connect(&self.admin_url).await.unwrap();
        let _ = admin.execute_unprepared(&drop_sql(&self.db_name)).await;
        self.dropped = true;
    }
}

impl Drop for TestApp {
    /// Runs when a test panics before `cleanup`. `Drop` can't await, so the database is dropped
    /// from a short-lived thread with its own runtime.
    fn drop(&mut self) {
        if self.dropped {
            return;
        }
        let (base, sql) = (self.admin_url.clone(), drop_sql(&self.db_name));
        let _ = std::thread::spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() else { return };
            rt.block_on(async {
                if let Ok(admin) = Database::connect(&base).await {
                    let _ = admin.execute_unprepared(&sql).await;
                }
            });
        })
        .join();
    }
}

fn drop_sql(name: &str) -> String {
    format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)")
}
