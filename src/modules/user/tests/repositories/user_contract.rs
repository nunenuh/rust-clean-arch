//! One suite for `UserRepository`, run on every backend.
//! Postgres runs only when `TEST_PSQL_URL` is set.

use chrono::{Duration, TimeZone, Utc};

use super::user_memory::MemoryUserRepository;
use crate::dbase::tests::test_db::TestDb;
use crate::modules::user::domain::{Email, PasswordHash, User, UserError, UserId, UserRepository};
use crate::modules::user::repositories::PsqlUserRepository;
use crate::shared::domain::{PageRequest, Role};

fn user(email: &str, minute: i64) -> User {
    let at = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap() + Duration::minutes(minute);
    User::new(Email::parse(email).unwrap(), PasswordHash::new(format!("hash-{email}")), Role::Member, at)
}

async fn run_contract(repo: &dyn UserRepository) {
    // insert + get + find_by_email
    let a = user("a@x.io", 1);
    repo.insert(&a, &[]).await.unwrap();
    assert_eq!(repo.get(a.id).await.unwrap(), Some(a.clone()));
    assert_eq!(repo.get(UserId::generate()).await.unwrap(), None);
    assert_eq!(repo.find_by_email(&a.email).await.unwrap(), Some(a.clone()));
    assert_eq!(repo.find_by_email(&Email::parse("none@x.io").unwrap()).await.unwrap(), None);

    // the store itself refuses a second user with the same email
    assert_eq!(repo.insert(&user("a@x.io", 2), &[]).await, Err(UserError::EmailTaken));

    // update + stale write
    let mut changed = a.clone();
    changed.change_role(Role::Admin, a.created_at + Duration::minutes(5));
    let saved = repo.update(&changed).await.unwrap();
    assert_eq!((saved.role, saved.version), (Role::Admin, a.version + 1));
    assert_eq!(repo.get(a.id).await.unwrap(), Some(saved.clone()));
    assert_eq!(repo.update(&a).await, Err(UserError::Conflict));
    assert_eq!(repo.update(&user("ghost@x.io", 0)).await, Err(UserError::NotFound));

    // list: newest first, paged
    repo.insert(&user("b@x.io", 2), &[]).await.unwrap();
    repo.insert(&user("c@x.io", 3), &[]).await.unwrap();
    let page1 = repo.list(PageRequest::new(Some(1), Some(2))).await.unwrap();
    assert_eq!(page1.total, 3);
    assert_eq!(page1.items.iter().map(|u| u.email.as_str()).collect::<Vec<_>>(), ["c@x.io", "b@x.io"]);
    let far = repo.list(PageRequest::new(Some(u64::MAX), Some(100))).await.unwrap();
    assert!(far.items.is_empty());
}

#[tokio::test]
async fn memory_backend_meets_the_contract() {
    run_contract(&MemoryUserRepository::default()).await;
}

#[tokio::test]
async fn psql_backend_meets_the_contract() {
    let Some(t) = TestDb::create().await else { return };
    run_contract(&PsqlUserRepository::new(t.db.clone())).await;
    t.drop_db().await;
}
