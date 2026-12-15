use std::sync::Arc;

use uuid::Uuid;

use super::domain::{
    AccessTokenIssuer, Account, AuthError, RefreshToken, RefreshTokenRepository, SecretGenerator, Session,
    SessionRules, Unusable, UserDirectory,
};
use crate::shared::domain::{Clock, Ctx};

// ---------- shared step ----------

/// A new refresh token (not yet saved) and the session the client gets.
/// Used by `Login` (new family) and `Refresh` (same family, same start).
fn mint(
    access: &dyn AccessTokenIssuer,
    secrets: &dyn SecretGenerator,
    account: &Account,
    family: (Uuid, chrono::DateTime<chrono::Utc>),
    now: chrono::DateTime<chrono::Utc>,
    rules: &SessionRules,
) -> Result<(RefreshToken, Session), AuthError> {
    let secret = secrets.generate();
    let token = RefreshToken::new(account.id, family, secrets.hash(&secret), now, rules);
    let (access_token, expires_in_seconds) = access.issue(account, now)?;
    Ok((token, Session { access_token, expires_in_seconds, refresh_token: secret }))
}

// ---------- login ----------

pub struct LoginInput {
    pub email: String,
    pub password: String,
}

pub struct Login {
    users: Arc<dyn UserDirectory>,
    tokens: Arc<dyn RefreshTokenRepository>,
    access: Arc<dyn AccessTokenIssuer>,
    secrets: Arc<dyn SecretGenerator>,
    clock: Arc<dyn Clock>,
    rules: SessionRules,
}

impl Login {
    pub fn new(
        users: Arc<dyn UserDirectory>,
        tokens: Arc<dyn RefreshTokenRepository>,
        access: Arc<dyn AccessTokenIssuer>,
        secrets: Arc<dyn SecretGenerator>,
        clock: Arc<dyn Clock>,
        rules: SessionRules,
    ) -> Self {
        Self { users, tokens, access, secrets, clock, rules }
    }

    #[tracing::instrument(skip(self, input), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, input: LoginInput) -> Result<Session, AuthError> {
        // 2. check
        let account = self.users.check_password(ctx, &input.email, &input.password).await?;
        // 4. compute: a new family per login
        let now = self.clock.now();
        let (token, session) = mint(&*self.access, &*self.secrets, &account, (Uuid::now_v7(), now), now, &self.rules)?;
        // 5. write
        self.tokens.insert(&token).await?;
        Ok(session)
    }
}

// ---------- refresh ----------

pub struct RefreshInput {
    pub refresh_token: String,
}

pub struct Refresh {
    users: Arc<dyn UserDirectory>,
    tokens: Arc<dyn RefreshTokenRepository>,
    access: Arc<dyn AccessTokenIssuer>,
    secrets: Arc<dyn SecretGenerator>,
    clock: Arc<dyn Clock>,
    rules: SessionRules,
}

impl Refresh {
    pub fn new(
        users: Arc<dyn UserDirectory>,
        tokens: Arc<dyn RefreshTokenRepository>,
        access: Arc<dyn AccessTokenIssuer>,
        secrets: Arc<dyn SecretGenerator>,
        clock: Arc<dyn Clock>,
        rules: SessionRules,
    ) -> Self {
        Self { users, tokens, access, secrets, clock, rules }
    }

    /// Spends the presented token and returns the next one. Presenting a spent token again
    /// means it leaked: the whole family is revoked, so the thief and the owner both log in again.
    #[tracing::instrument(skip(self, input), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, input: RefreshInput) -> Result<Session, AuthError> {
        // 2. load: the token, and the account as stored now (its role may have changed)
        let old =
            self.tokens.find_by_hash(&self.secrets.hash(&input.refresh_token)).await?.ok_or(AuthError::InvalidToken)?;
        let account = self.users.get(ctx, old.user_id).await?;
        // 3. decide
        let now = self.clock.now();
        match old.check_usable(now, &self.rules) {
            Ok(()) => {}
            // The one write that answers a failed check: a replayed token means theft.
            Err(Unusable::Reused) => return self.revoke_stolen(&old).await,
            Err(Unusable::Expired | Unusable::Revoked) => return Err(AuthError::InvalidToken),
        }
        let account = account.ok_or(AuthError::InvalidToken)?; // a removed user can't refresh
        // 4. compute
        let (next, session) =
            mint(&*self.access, &*self.secrets, &account, (old.family_id, old.session_started_at), now, &self.rules)?;
        // 5. write: spend + issue together; losing a race counts as reuse
        if !self.tokens.rotate(&old, &next, now).await? {
            return self.revoke_stolen(&old).await;
        }
        Ok(session)
    }

    async fn revoke_stolen(&self, token: &RefreshToken) -> Result<Session, AuthError> {
        tracing::warn!(user_id = %token.user_id, family_id = %token.family_id, "refresh token reused; family revoked");
        self.tokens.revoke_family(token.family_id, self.clock.now()).await?;
        Err(AuthError::InvalidToken)
    }
}

// ---------- logout ----------

pub struct Logout {
    tokens: Arc<dyn RefreshTokenRepository>,
    secrets: Arc<dyn SecretGenerator>,
    clock: Arc<dyn Clock>,
}

impl Logout {
    pub fn new(
        tokens: Arc<dyn RefreshTokenRepository>,
        secrets: Arc<dyn SecretGenerator>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self { tokens, secrets, clock }
    }

    /// Ends the session the refresh token belongs to. Unknown tokens succeed too (nothing to end).
    /// The access token stays valid until it expires (`JWT__ACCESS_TTL_MINUTES`).
    #[tracing::instrument(skip(self, refresh_token), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, refresh_token: &str) -> Result<(), AuthError> {
        // 2. load
        let Some(token) = self.tokens.find_by_hash(&self.secrets.hash(refresh_token)).await? else {
            return Ok(());
        };
        // 5. write
        self.tokens.revoke_family(token.family_id, self.clock.now()).await
    }
}

// ---------- purge (daily job) ----------

/// Deletes refresh tokens that can never be used again. Runs daily from the worker; safe to run twice.
pub struct PurgeDeadTokens {
    tokens: Arc<dyn RefreshTokenRepository>,
    clock: Arc<dyn Clock>,
}

impl PurgeDeadTokens {
    /// Revoked tokens are kept a day, so a replay right after logout is still logged as reuse.
    const KEEP_REVOKED_HOURS: i64 = 24;

    pub fn new(tokens: Arc<dyn RefreshTokenRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { tokens, clock }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx) -> Result<u64, AuthError> {
        if !ctx.is_admin() {
            return Err(AuthError::InvalidToken); // only the app (System) purges
        }
        let now = self.clock.now();
        let deleted = self.tokens.delete_dead(now, now - chrono::Duration::hours(Self::KEEP_REVOKED_HOURS)).await?;
        tracing::info!(deleted, "purged dead refresh tokens");
        Ok(deleted)
    }
}
