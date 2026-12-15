use crate::modules::user::domain::{Password, PasswordHash, PasswordHasher};
use crate::modules::user::services::Argon2Hasher;

#[tokio::test]
async fn hashes_with_a_salt_and_verifies() {
    let hasher = Argon2Hasher::default();
    let password = Password::parse("correct horse").unwrap();

    let a = hasher.hash(&password).await.unwrap();
    let b = hasher.hash(&password).await.unwrap();
    assert!(a.as_str().starts_with("$argon2id$"));
    assert_ne!(a, b, "a fresh salt every time");

    assert!(hasher.verify("correct horse", &a).await.unwrap());
    assert!(!hasher.verify("wrong horse", &a).await.unwrap());
}

#[tokio::test]
async fn a_broken_stored_hash_is_an_error_not_a_match() {
    let err = Argon2Hasher::default().verify("x", &PasswordHash::new("not-a-hash".into())).await;
    assert!(err.is_err());
}
