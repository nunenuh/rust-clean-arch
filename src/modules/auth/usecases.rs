use std::sync::Arc;

use chrono::Duration;
use uuid::Uuid;

use super::domain::{
    AccessTokenIssuer, Account, AuthError, RefreshToken, RefreshTokenRepository, SecretGenerator, Session, Unusable,
    UserDirectory,
};
use crate::shared::domain::{Clock, Ctx};

// ---------- shared step ----------

/// Starting a session (login) and continuing one (refresh) both mint an access token and a
/// refresh secret. Built once in `build_with` and shared by both usecases.
#[derive(Clone)]
pub(crate) struct Sessions {
    pub tokens: Arc<dyn RefreshTokenRepository>,
    pub access: Arc<dyn AccessTokenIssuer>,
    pub secrets: Arc<dyn SecretGenerator>,
    pub clock: Arc<dyn Clock>,
    pub refresh_ttl: Duration,
}

impl Sessions {
    /// A new refresh token (not yet saved) and the session the client will get.
    fn mint(&self, account: &Account, family_id: Uuid) -> Result<(RefreshToken, Session), AuthError> {
        let now = self.clock.now();
        let secret = self.secrets.generate();
        let token = RefreshToken::new(account.id, family_id, self.secrets.hash(&secret), now, self.refresh_ttl);
        let (access_token, expires_in_seconds) = self.access.issue(account, now)?;
        Ok((token, Session { access_token, expires_in_seconds, refresh_token: secret }))
    }
}

// ---------- login ----------

pub struct LoginInput {
    pub email: String,
    pub password: String,
}

pub struct Login {
    users: Arc<dyn UserDirectory>,
    sessions: Sessions,
}

impl Login {
    pub(crate) fn new(users: Arc<dyn UserDirectory>, sessions: Sessions) -> Self {
        Self { users, sessions }
    }

    #[tracing::instrument(skip(self, input), fields(request_id = %ctx.request_id))]
    pub async fn execute(&self, ctx: &Ctx, input: LoginInput) -> Result<Session, AuthError> {
        // 2. check
        let account = self.users.check_password(ctx, &input.email, &input.password).await?;
        // 4. compute: a new family per login
        let (token, session) = self.sessions.mint(&account, Uuid::now_v7())?;
        // 5. write
        self.sessions.tokens.insert(&token).await?;
        Ok(session)
    }
}

// ---------- refresh ----------

pub struct RefreshInput {
    pub refresh_token: String,
}

pub struct Refresh {
    users: Arc<dyn UserDirectory>,
    sessions: Sessions,
}

impl Refresh {
    pub(crate) fn new(users: Arc<dyn UserDirectory>, sessions: Sessions) -> Self {
        Self { users, sessions }
    }

    /// Spends the presented token and returns the next one. Presenting a spent token again
    /// means it leaked: the whole family is revoked, so the thief and the owner both log in again.
    #[tracing::instrument(skip(self, input), fields(request_id = %ctx.request_id))]
    pub async fn execute(&self, ctx: &Ctx, input: RefreshInput) -> Result<Session, AuthError> {
        let s = &self.sessions;
        // 2. load
        let hash = s.secrets.hash(&input.refresh_token);
        let old = s.tokens.find_by_hash(&hash).await?.ok_or(AuthError::InvalidToken)?;
        // 3. decide
        match old.check_usable(s.clock.now()) {
            Ok(()) => {}
            Err(Unusable::Reused) => return self.revoke_stolen(&old).await,
            Err(Unusable::Expired | Unusable::Revoked) => return Err(AuthError::InvalidToken),
        }
        // the role may have changed since login; a deleted user can't refresh
        let account = self.users.get(old.user_id).await?.ok_or(AuthError::InvalidToken)?;
        // 4. compute
        let (next, session) = s.mint(&account, old.family_id)?;
        // 5. write: spend + issue together; losing a race counts as reuse
        if !s.tokens.rotate(&old, &next, s.clock.now()).await? {
            return self.revoke_stolen(&old).await;
        }
        Ok(session)
    }

    async fn revoke_stolen(&self, token: &RefreshToken) -> Result<Session, AuthError> {
        tracing::warn!(user_id = %token.user_id, family_id = %token.family_id, "refresh token reused; family revoked");
        self.sessions.tokens.revoke_family(token.family_id, self.sessions.clock.now()).await?;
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
    /// The access token stays valid until it expires (at most `JWT__ACCESS_TTL_MINUTES`).
    #[tracing::instrument(skip(self, refresh_token), fields(request_id = %ctx.request_id))]
    pub async fn execute(&self, ctx: &Ctx, refresh_token: &str) -> Result<(), AuthError> {
        if let Some(token) = self.tokens.find_by_hash(&self.secrets.hash(refresh_token)).await? {
            self.tokens.revoke_family(token.family_id, self.clock.now()).await?;
        }
        Ok(())
    }
}
