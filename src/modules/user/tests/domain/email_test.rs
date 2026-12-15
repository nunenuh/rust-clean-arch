use crate::modules::user::domain::{Email, UserError};

#[test]
fn trims_and_lower_cases() {
    assert_eq!(Email::parse("  Ann@Example.COM ").unwrap().as_str(), "ann@example.com");
}

#[test]
fn rejects_malformed() {
    for bad in [
        "",
        "ann",
        "@x.io",
        "ann@",
        "ann@x",
        "ann@.io",
        "ann@x.",
        "a b@x.io",
        "a@b@x.io",
        "\"a\"@x.io",
        "a\u{7}@x.io",
        "ïnn@x.io",
    ] {
        assert_eq!(Email::parse(bad), Err(UserError::InvalidEmail), "{bad:?}");
    }
}

#[test]
fn rejects_longer_than_254() {
    let long = format!("{}@x.io", "a".repeat(250));
    assert_eq!(Email::parse(&long), Err(UserError::InvalidEmail));
}
