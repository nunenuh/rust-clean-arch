use crate::modules::user::domain::{Password, PasswordHash, UserError};

#[test]
fn length_is_8_to_128() {
    assert_eq!(Password::parse("1234567"), Err(UserError::InvalidPassword));
    assert!(Password::parse("12345678").is_ok());
    assert!(Password::parse(&"x".repeat(128)).is_ok());
    assert_eq!(Password::parse(&"x".repeat(129)), Err(UserError::InvalidPassword));
}

#[test]
fn never_printed() {
    let p = Password::parse("super-secret").unwrap();
    assert!(!format!("{p:?}").contains("super-secret"));
    let h = PasswordHash::new("$argon2id$secret".into());
    assert!(!format!("{h:?}").contains("secret"));
}
