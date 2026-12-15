use chrono::{DateTime, Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::domain::{Actor, AuthError, Role, TokenVerifier};

/// HS256 JWT access tokens. Verifies for every module; `issue` is used by `auth` (and tests).
pub struct JwtHs256 {
    encoding: EncodingKey,
    decoding: DecodingKey,
    validation: Validation,
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: Uuid,
    role: String,
    exp: i64,
    iat: i64,
}

impl JwtHs256 {
    /// HS256 needs at least 256 bits of key.
    pub const MIN_SECRET_BYTES: usize = 32;

    /// Refuses short secrets and the `.env.example` placeholder.
    pub fn new(secret: &SecretString) -> Result<Self, AuthError> {
        let bytes = secret.expose_secret().as_bytes();
        if bytes.len() < Self::MIN_SECRET_BYTES || secret.expose_secret().starts_with("change-me") {
            return Err(AuthError::InvalidKey);
        }
        let mut validation = Validation::new(Algorithm::HS256);
        validation.leeway = 0;
        Ok(Self {
            encoding: EncodingKey::from_secret(bytes).map_err(|_| AuthError::InvalidKey)?,
            decoding: DecodingKey::from_secret(bytes).map_err(|_| AuthError::InvalidKey)?,
            validation,
        })
    }

    /// Create an access token for a user.
    pub fn issue(&self, user_id: Uuid, role: Role, now: DateTime<Utc>, ttl: Duration) -> Result<String, AuthError> {
        let claims =
            Claims { sub: user_id, role: role.as_str().to_owned(), iat: now.timestamp(), exp: (now + ttl).timestamp() };
        encode(&Header::new(Algorithm::HS256), &claims, &self.encoding).map_err(|_| AuthError::InvalidToken)
    }
}

impl TokenVerifier for JwtHs256 {
    fn verify(&self, token: &str) -> Result<Actor, AuthError> {
        let data = decode::<Claims>(token, &self.decoding, &self.validation).map_err(|_| AuthError::InvalidToken)?;
        let role = Role::parse(&data.claims.role).ok_or(AuthError::InvalidToken)?;
        Ok(Actor::User { id: data.claims.sub, role })
    }
}
