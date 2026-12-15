//! One suite for `RefreshTokenRepository`, run on every backend.
//! Postgres runs only when `TEST_PSQL_URL` is set.

use chrono::{Duration, TimeZone, Utc};
use uuid::Uuid;

use super::token_memory::MemoryRefreshTokenRepository;
use crate::dbase::tests::test_db::TestDb;
use crate::modules::auth::domain::{RefreshToken, RefreshTokenRepository, TokenHash};
use crate::modules::auth::repositories::PsqlRefreshTokenRepository;
use crate::modules::auth::tests::fakes::rules;

fn token(user_id: Uuid, family_id: Uuid, hash: &str) -> RefreshToken {
    let now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    RefreshToken::new(user_id, (family_id, now), TokenHash(hash.into()), now, &rules())
}

async fn run_contract(repo: &dyn RefreshTokenRepository, user_id: Uuid) {
    let family = Uuid::now_v7();
    let first = token(user_id, family, "h1");
    repo.insert(&first).await.unwrap();
    assert_eq!(repo.find_by_hash(&TokenHash("h1".into())).await.unwrap(), Some(first.clone()));
    assert_eq!(repo.find_by_hash(&TokenHash("none".into())).await.unwrap(), None);

    // rotate once: old spent, next stored
    let now = first.created_at + Duration::minutes(1);
    let second = token(user_id, family, "h2");
    assert!(repo.rotate(&first, &second, now).await.unwrap());
    assert_eq!(repo.find_by_hash(&TokenHash("h1".into())).await.unwrap().unwrap().used_at, Some(now));
    assert!(repo.find_by_hash(&TokenHash("h2".into())).await.unwrap().is_some());

    // rotating the spent token again writes nothing
    let third = token(user_id, family, "h3");
    assert!(!repo.rotate(&first, &third, now).await.unwrap());
    assert_eq!(repo.find_by_hash(&TokenHash("h3".into())).await.unwrap(), None);

    // revoke the family; other families untouched
    let other = token(user_id, Uuid::now_v7(), "other");
    repo.insert(&other).await.unwrap();
    repo.revoke_family(family, now).await.unwrap();
    assert_eq!(repo.find_by_hash(&TokenHash("h2".into())).await.unwrap().unwrap().revoked_at, Some(now));
    assert_eq!(repo.find_by_hash(&TokenHash("other".into())).await.unwrap().unwrap().revoked_at, None);
    // a revoked token can't be rotated
    assert!(!repo.rotate(&second, &third, now).await.unwrap());

    // two refreshes of the same token at once: exactly one wins
    let race = Uuid::now_v7();
    let live = token(user_id, race, "race");
    repo.insert(&live).await.unwrap();
    let (a, b) = (token(user_id, race, "race-a"), token(user_id, race, "race-b"));
    let (ra, rb) = tokio::join!(repo.rotate(&live, &a, now), repo.rotate(&live, &b, now));
    assert_eq!([ra.unwrap(), rb.unwrap()].iter().filter(|won| **won).count(), 1);

    // purge: revoked long ago and expired go; spent-but-live (replay evidence) and fresh stay
    let later = now + Duration::days(2);
    let deleted = repo.delete_dead(later, later - Duration::hours(24)).await.unwrap();
    assert_eq!(deleted, 2, "h1 and h2: their family was revoked two days ago");
    assert!(repo.find_by_hash(&TokenHash("h1".into())).await.unwrap().is_none());
    assert!(repo.find_by_hash(&TokenHash("race".into())).await.unwrap().is_some(), "spent, unexpired: kept");
    assert!(repo.find_by_hash(&TokenHash("other".into())).await.unwrap().is_some());
    let expired = repo.delete_dead(now + Duration::days(31), now).await.unwrap();
    assert_eq!(expired, 3, "other, race and the race winner's next: all past 30 days");
}

#[tokio::test]
async fn memory_backend_meets_the_contract() {
    run_contract(&MemoryRefreshTokenRepository::default(), Uuid::now_v7()).await;
}

#[tokio::test]
async fn psql_backend_meets_the_contract() {
    use sea_orm::{ActiveModelTrait, Set};

    use crate::dbase::psql::models::user;

    let Some(t) = TestDb::create().await else { return };
    // refresh_tokens.user_id references users
    let user_id = Uuid::now_v7();
    user::ActiveModel {
        id: Set(user_id),
        email: Set("a@x.io".into()),
        password_hash: Set("h".into()),
        role: Set("member".into()),
        created_at: Set(Utc::now()),
        updated_at: Set(Utc::now()),
        version: Set(1),
    }
    .insert(&t.db)
    .await
    .unwrap();
    run_contract(&PsqlRefreshTokenRepository::new(t.db.clone()), user_id).await;
    t.drop_db().await;
}
