use std::fmt;

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use crate::shared::domain::{Ctx, Role};

// ---------- values ----------

/// Who a session belongs to, as far as `auth` needs to know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Account {
    pub id: Uuid,
    pub role: Role,
}

/// SHA-256 (hex) of a refresh token's secret. Only the hash is stored.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct TokenHash(pub String);

impl fmt::Debug for TokenHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokenHash(***)")
    }
}

/// What the client gets after login or refresh. The refresh secret leaves the server only here.
#[derive(Clone, PartialEq, Eq)]
pub struct Session {
    pub access_token: String,
    pub expires_in_seconds: i64,
    pub refresh_token: String,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session").field("expires_in_seconds", &self.expires_in_seconds).finish_non_exhaustive()
    }
}

/// How long tokens live. A refresh token lives `refresh_ttl`; a whole session (every token since
/// one login) at most `session_max_age`, however often it refreshes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionRules {
    pub refresh_ttl: Duration,
    pub session_max_age: Duration,
}

// ---------- entity ----------

/// One refresh token. Usable once: refreshing spends it and issues the next one in the same family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshToken {
    pub id: Uuid,
    pub user_id: Uuid,
    /// Shared by every token since one login.
    pub family_id: Uuid,
    /// When that login happened. Caps the whole session's age.
    pub session_started_at: DateTime<Utc>,
    pub token_hash: TokenHash,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
}

/// Why a presented refresh token can't be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unusable {
    Expired,
    Revoked,
    /// Already spent: someone replayed it, so the family is treated as stolen.
    Reused,
}

impl RefreshToken {
    /// `family` is the session's id and start time (new on login, kept on refresh).
    pub fn new(
        user_id: Uuid,
        family: (Uuid, DateTime<Utc>),
        token_hash: TokenHash,
        now: DateTime<Utc>,
        rules: &SessionRules,
    ) -> Self {
        let (family_id, session_started_at) = family;
        Self {
            id: Uuid::now_v7(),
            user_id,
            family_id,
            session_started_at,
            token_hash,
            created_at: now,
            expires_at: (now + rules.refresh_ttl).min(session_started_at + rules.session_max_age),
            used_at: None,
            revoked_at: None,
        }
    }

    pub fn check_usable(&self, now: DateTime<Utc>, rules: &SessionRules) -> Result<(), Unusable> {
        if self.revoked_at.is_some() {
            Err(Unusable::Revoked)
        } else if self.used_at.is_some() {
            Err(Unusable::Reused)
        } else if now >= self.expires_at || now >= self.session_started_at + rules.session_max_age {
            Err(Unusable::Expired)
        } else {
            Ok(())
        }
    }
}

// ---------- errors ----------

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum AuthError {
    /// Same answer for unknown email and wrong password.
    #[error("wrong email or password")]
    InvalidCredentials,
    #[error("refresh token is invalid or expired")]
    InvalidToken,
    #[error("service unavailable")]
    Unavailable,
}

// ---------- outputs ----------

/// What `auth` needs from `user` (implemented in `services/` over `user`'s public usecases).
#[async_trait]
pub trait UserDirectory: Send + Sync {
    /// `InvalidCredentials` for an unknown email or a wrong password.
    async fn check_password(&self, ctx: &Ctx, email: &str, password: &str) -> Result<Account, AuthError>;
    /// The account as stored now (its role may have changed since login).
    async fn get(&self, ctx: &Ctx, id: Uuid) -> Result<Option<Account>, AuthError>;
}

#[async_trait]
pub trait RefreshTokenRepository: Send + Sync {
    async fn insert(&self, token: &RefreshToken) -> Result<(), AuthError>;
    async fn find_by_hash(&self, hash: &TokenHash) -> Result<Option<RefreshToken>, AuthError>;
    /// In one transaction: mark `old` used and insert `next`, only if `old` is still unused and not revoked.
    /// `Ok(false)` if someone spent or revoked `old` first (nothing is written).
    async fn rotate(&self, old: &RefreshToken, next: &RefreshToken, now: DateTime<Utc>) -> Result<bool, AuthError>;
    /// Revoke every unrevoked token of a family (logout, or reuse detected), including one a
    /// concurrent `rotate` commits while this runs.
    async fn revoke_family(&self, family_id: Uuid, now: DateTime<Utc>) -> Result<(), AuthError>;
    /// Delete tokens that can never be used again: expired, or revoked before `revoked_before`.
    /// Spent but unexpired tokens stay: they are how a replay is recognised. Returns how many went.
    async fn delete_dead(&self, now: DateTime<Utc>, revoked_before: DateTime<Utc>) -> Result<u64, AuthError>;
}

/// Signs short-lived access tokens.
pub trait AccessTokenIssuer: Send + Sync {
    /// The token and how many seconds it lives.
    fn issue(&self, account: &Account, now: DateTime<Utc>) -> Result<(String, i64), AuthError>;
}

/// Random refresh secrets and their hashes. Behind a trait because tests need fixed values.
pub trait SecretGenerator: Send + Sync {
    fn generate(&self) -> String;
    fn hash(&self, secret: &str) -> TokenHash;
}
