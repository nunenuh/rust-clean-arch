//! One suite for `ProjectRepository`, run on every backend.
//! Postgres runs only when `TEST_PSQL_URL` is set.

use chrono::{Duration, TimeZone, Utc};
use uuid::Uuid;

use super::project_memory::MemoryProjectRepository;
use crate::dbase::tests::test_db::TestDb;
use crate::modules::project::domain::{Project, ProjectError, ProjectId, ProjectName, ProjectPatch, ProjectRepository};
use crate::modules::project::repositories::PsqlProjectRepository;
use crate::shared::domain::PageRequest;

fn project(owner: Uuid, name: &str, minute: i64) -> Project {
    let at = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap() + Duration::minutes(minute);
    Project::new(owner, ProjectName::parse(name).unwrap(), Some("d".into()), at)
}

async fn run_contract(repo: &dyn ProjectRepository) {
    let owner = Uuid::now_v7();

    // insert + get
    let a = project(owner, "a", 1);
    repo.insert(&a).await.unwrap();
    assert_eq!(repo.get(a.id).await.unwrap(), Some(a.clone()));
    assert_eq!(repo.get(ProjectId::generate()).await.unwrap(), None);
    assert_eq!(repo.insert(&a).await, Err(ProjectError::AlreadyExists));

    // update
    let mut changed = a.clone();
    let patch = ProjectPatch { name: Some(ProjectName::parse("a2").unwrap()), description: Some(None) };
    changed.apply(patch, a.created_at + Duration::minutes(5));
    let saved = repo.update(&changed).await.unwrap();
    assert_eq!(saved.version, a.version + 1);
    assert_eq!(repo.get(a.id).await.unwrap(), Some(saved.clone()));
    assert_eq!(repo.update(&project(owner, "ghost", 0)).await, Err(ProjectError::NotFound));

    // stale write: `a` was read before `changed` was saved
    let mut stale = a.clone();
    stale.apply(ProjectPatch::default(), a.created_at + Duration::minutes(6));
    assert_eq!(repo.update(&stale).await, Err(ProjectError::Conflict));
    assert_eq!(repo.get(a.id).await.unwrap(), Some(saved));

    // list: only this owner's, newest first, paged
    let b = project(owner, "b", 2);
    let c = project(owner, "c", 3);
    repo.insert(&b).await.unwrap();
    repo.insert(&c).await.unwrap();
    repo.insert(&project(Uuid::now_v7(), "other", 4)).await.unwrap();

    let page1 = repo.list_by_owner(owner, PageRequest::new(Some(1), Some(2))).await.unwrap();
    assert_eq!(page1.total, 3);
    assert_eq!(page1.items.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["c", "b"]);
    let page2 = repo.list_by_owner(owner, PageRequest::new(Some(2), Some(2))).await.unwrap();
    assert_eq!(page2.items.len(), 1);

    // a page far past the end is empty, not an error
    let far = repo.list_by_owner(owner, PageRequest::new(Some(u64::MAX), Some(100))).await.unwrap();
    assert!(far.items.is_empty());

    // delete
    repo.delete(a.id).await.unwrap();
    assert_eq!(repo.get(a.id).await.unwrap(), None);
}

#[tokio::test]
async fn memory_backend_meets_the_contract() {
    run_contract(&MemoryProjectRepository::default()).await;
}

#[tokio::test]
async fn psql_backend_meets_the_contract() {
    let Some(t) = TestDb::create().await else { return };
    run_contract(&PsqlProjectRepository::new(t.db.clone())).await;
    t.drop_db().await;
}
