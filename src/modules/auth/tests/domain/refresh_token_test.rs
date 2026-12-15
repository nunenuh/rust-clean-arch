use chrono::{Duration, TimeZone, Utc};
use uuid::Uuid;

use crate::modules::auth::domain::{RefreshToken, TokenHash, Unusable};

fn token() -> RefreshToken {
    let now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    RefreshToken::new(Uuid::now_v7(), Uuid::now_v7(), TokenHash("h".into()), now, Duration::days(30))
}

#[test]
fn usable_until_it_expires() {
    let t = token();
    assert_eq!(t.check_usable(t.created_at), Ok(()));
    assert_eq!(t.check_usable(t.expires_at), Err(Unusable::Expired));
}

#[test]
fn spent_tokens_count_as_reuse_and_revoked_wins() {
    let mut t = token();
    t.used_at = Some(t.created_at);
    assert_eq!(t.check_usable(t.created_at), Err(Unusable::Reused));
    t.revoked_at = Some(t.created_at);
    assert_eq!(t.check_usable(t.created_at), Err(Unusable::Revoked));
}

#[test]
fn hash_is_never_printed() {
    assert!(!format!("{:?}", TokenHash("abc".into())).contains("abc"));
}
