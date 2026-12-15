use std::sync::Arc;

use chrono::{DateTime, Duration, Utc};

use crate::modules::auth::domain::{AccessTokenIssuer, Account, AuthError};
use crate::shared::services::JwtHs256;

/// Access tokens signed with the app's shared HS256 key (the one every module verifies with).
pub struct JwtAccessTokens {
    jwt: Arc<JwtHs256>,
    ttl: Duration,
}

impl JwtAccessTokens {
    pub fn new(jwt: Arc<JwtHs256>, ttl: Duration) -> Self {
        Self { jwt, ttl }
    }
}

impl AccessTokenIssuer for JwtAccessTokens {
    fn issue(&self, account: &Account, now: DateTime<Utc>) -> Result<(String, i64), AuthError> {
        let token = self.jwt.issue(account.id, account.role, now, self.ttl).map_err(|e| {
            tracing::error!(error = %e, "sign access token");
            AuthError::Unavailable
        })?;
        Ok((token, self.ttl.num_seconds()))
    }
}
