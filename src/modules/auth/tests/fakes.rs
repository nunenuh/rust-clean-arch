use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use super::repositories::token_memory::MemoryRefreshTokenRepository;
use crate::modules::auth::domain::{
    AccessTokenIssuer, Account, AuthError, SecretGenerator, SessionRules, TokenHash, UserDirectory,
};
use crate::modules::auth::{AuthState, Outputs, build_with};
use crate::shared::domain::{Ctx, Role};
use crate::shared::tests::fakes::FixedClock;

/// Users by email, password "pw" for all. Roles can be changed by the test.
#[derive(Default)]
pub(crate) struct FakeDirectory {
    pub(crate) accounts: Mutex<HashMap<String, Account>>,
}

impl FakeDirectory {
    pub(crate) fn add(&self, email: &str, role: Role) -> Account {
        let account = Account { id: Uuid::now_v7(), role };
        self.accounts.lock().unwrap().insert(email.into(), account);
        account
    }
}

#[async_trait]
impl UserDirectory for FakeDirectory {
    async fn check_password(&self, _ctx: &Ctx, email: &str, password: &str) -> Result<Account, AuthError> {
        match self.accounts.lock().unwrap().get(email) {
            Some(a) if password == "pw" => Ok(*a),
            _ => Err(AuthError::InvalidCredentials),
        }
    }

    async fn get(&self, _ctx: &Ctx, id: Uuid) -> Result<Option<Account>, AuthError> {
        Ok(self.accounts.lock().unwrap().values().find(|a| a.id == id).copied())
    }
}

/// `access:<id>:<role>`, 900 seconds.
pub(crate) struct FakeAccess;

impl AccessTokenIssuer for FakeAccess {
    fn issue(&self, account: &Account, _now: DateTime<Utc>) -> Result<(String, i64), AuthError> {
        Ok((format!("access:{}:{}", account.id, account.role.as_str()), 900))
    }
}

/// `secret-1`, `secret-2`, ...; hash is `h:<secret>`.
#[derive(Default)]
pub(crate) struct CountingSecrets(AtomicU32);

impl SecretGenerator for CountingSecrets {
    fn generate(&self) -> String {
        format!("secret-{}", self.0.fetch_add(1, Ordering::SeqCst) + 1)
    }

    fn hash(&self, secret: &str) -> TokenHash {
        TokenHash(format!("h:{secret}"))
    }
}

/// 30-day tokens, 90-day sessions.
pub(crate) fn rules() -> SessionRules {
    SessionRules { refresh_ttl: Duration::days(30), session_max_age: Duration::days(90) }
}

pub(crate) struct World {
    pub(crate) state: AuthState,
    pub(crate) users: Arc<FakeDirectory>,
    pub(crate) clock: Arc<FixedClock>,
}

pub(crate) fn world() -> World {
    let users = Arc::new(FakeDirectory::default());
    let clock = Arc::new(FixedClock::at(2026, 1, 1));
    let outputs = Outputs {
        users: users.clone(),
        tokens: Arc::new(MemoryRefreshTokenRepository::default()),
        access: Arc::new(FakeAccess),
        secrets: Arc::new(CountingSecrets::default()),
    };
    let state = build_with(outputs, clock.clone(), rules());
    World { state, users, clock }
}
