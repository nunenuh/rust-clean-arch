use chrono::{Duration, TimeZone, Utc};
use uuid::Uuid;

use crate::modules::auth::domain::{RefreshToken, TokenHash, Unusable};
use crate::modules::auth::tests::fakes::rules;

fn token() -> RefreshToken {
    let now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    RefreshToken::new(Uuid::now_v7(), (Uuid::now_v7(), now), TokenHash("h".into()), now, &rules())
}

#[test]
fn usable_until_it_expires() {
    let t = token();
    assert_eq!(t.check_usable(t.created_at, &rules()), Ok(()));
    assert_eq!(t.check_usable(t.expires_at, &rules()), Err(Unusable::Expired));
}

#[test]
fn spent_tokens_count_as_reuse_and_revoked_wins() {
    let mut t = token();
    t.used_at = Some(t.created_at);
    assert_eq!(t.check_usable(t.created_at, &rules()), Err(Unusable::Reused));
    t.revoked_at = Some(t.created_at);
    assert_eq!(t.check_usable(t.created_at, &rules()), Err(Unusable::Revoked));
}

#[test]
fn hash_is_never_printed() {
    assert!(!format!("{:?}", TokenHash("abc".into())).contains("abc"));
}

#[test]
fn a_session_ends_at_its_max_age_however_often_it_refreshes() {
    let start = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    // refreshed on day 80: a 30-day token would run to day 110, but the session stops at day 90
    let day80 = start + Duration::days(80);
    let t = RefreshToken::new(Uuid::now_v7(), (Uuid::now_v7(), start), TokenHash("h".into()), day80, &rules());
    assert_eq!(t.expires_at, start + Duration::days(90));
    assert_eq!(t.check_usable(start + Duration::days(90), &rules()), Err(Unusable::Expired));
}
