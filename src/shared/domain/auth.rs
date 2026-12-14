use super::ctx::Actor;

/// Checks an access token and says who it belongs to.
///
/// Shared because every module's HTTP input needs it. Issuing tokens belongs to the `auth` module.
pub trait TokenVerifier: Send + Sync {
    fn verify(&self, token: &str) -> Result<Actor, AuthError>;
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum AuthError {
    #[error("missing token")]
    MissingToken,
    #[error("invalid or expired token")]
    InvalidToken,
    #[error("invalid signing key: needs 32+ random bytes, not the placeholder")]
    InvalidKey,
}
