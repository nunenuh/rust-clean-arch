use chrono::{Duration, Utc};
use secrecy::SecretString;
use uuid::Uuid;

use crate::shared::domain::{Actor, AuthError, Role, TokenVerifier};
use crate::shared::services::JwtHs256;

const KEY: &str = "unit-test-key-0123456789abcdefghij";
const OTHER_KEY: &str = "another-test-key-0123456789abcdefgh";

fn jwt(secret: &str) -> JwtHs256 {
    JwtHs256::new(&SecretString::from(secret)).unwrap()
}

#[test]
fn issued_token_verifies_to_the_same_user() {
    let id = Uuid::now_v7();
    let token = jwt(KEY).issue(id, Role::Admin, Utc::now(), Duration::minutes(15)).unwrap();
    assert_eq!(jwt(KEY).verify(&token), Ok(Actor::User { id, role: Role::Admin }));
}

#[test]
fn expired_token_is_rejected() {
    let token =
        jwt(KEY).issue(Uuid::now_v7(), Role::Member, Utc::now() - Duration::hours(2), Duration::minutes(15)).unwrap();
    assert_eq!(jwt(KEY).verify(&token), Err(AuthError::InvalidToken));
}

#[test]
fn token_signed_with_another_secret_is_rejected() {
    let token = jwt(KEY).issue(Uuid::now_v7(), Role::Member, Utc::now(), Duration::minutes(15)).unwrap();
    assert_eq!(jwt(OTHER_KEY).verify(&token), Err(AuthError::InvalidToken));
}

#[test]
fn garbage_is_rejected() {
    assert_eq!(jwt(KEY).verify("not-a-token"), Err(AuthError::InvalidToken));
}

#[test]
fn short_or_placeholder_secret_is_refused() {
    for bad in ["k", "change-me-to-a-long-random-string-of-64-chars"] {
        assert!(matches!(JwtHs256::new(&SecretString::from(bad)), Err(AuthError::InvalidKey)), "{bad}");
    }
}
