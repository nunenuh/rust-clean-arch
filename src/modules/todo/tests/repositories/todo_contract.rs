//! One suite for `TodoRepository`, run on every backend. Postgres runs only when `TEST_PSQL_URL` is set.

use chrono::{Duration, TimeZone, Utc};
use uuid::Uuid;

use super::todo_memory::MemoryTodoRepository;
use crate::dbase::tests::test_db::TestDb;
use sea_orm::{ActiveModelTrait, Set};

use crate::dbase::psql::models::project;
use crate::modules::todo::domain::{Todo, TodoError, TodoId, TodoRepository, TodoTitle};
use crate::modules::todo::repositories::PsqlTodoRepository;
use crate::shared::domain::PageRequest;

fn todo(project_id: Uuid, title: &str, minute: i64) -> Todo {
    let at = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap() + Duration::minutes(minute);
    Todo::new(project_id, TodoTitle::parse(title).unwrap(), None, at)
}

async fn run_contract(repo: &dyn TodoRepository, project_a: Uuid, project_b: Uuid) {
    let a = todo(project_a, "a", 1);
    repo.insert(&a).await.unwrap();
    assert_eq!(repo.get(a.id).await.unwrap(), Some(a.clone()));
    assert_eq!(repo.get(TodoId::generate()).await.unwrap(), None);

    let mut changed = a.clone();
    changed.start(a.created_at + Duration::minutes(5)).unwrap();
    changed.mark_done(a.created_at + Duration::minutes(9)).unwrap();
    // two changes, one save: the version moves by one
    let saved = repo.update(&changed).await.unwrap();
    assert_eq!(saved.version, a.version + 1);
    assert_eq!(repo.get(a.id).await.unwrap(), Some(saved));
    assert_eq!(repo.update(&todo(project_a, "ghost", 0)).await, Err(TodoError::NotFound));

    // two callers start the same todo: the second write must lose
    let fresh = todo(project_a, "race", 1);
    repo.insert(&fresh).await.unwrap();
    let (mut first, mut second) = (fresh.clone(), fresh.clone());
    first.start(fresh.created_at + Duration::minutes(1)).unwrap();
    second.start(fresh.created_at + Duration::minutes(2)).unwrap();
    let first = repo.update(&first).await.unwrap();
    assert_eq!(repo.update(&second).await, Err(TodoError::Conflict));
    assert_eq!(repo.get(fresh.id).await.unwrap(), Some(first));
    repo.delete(fresh.id).await.unwrap();

    repo.insert(&todo(project_a, "b", 2)).await.unwrap();
    repo.insert(&todo(project_a, "c", 3)).await.unwrap();
    repo.insert(&todo(project_b, "other", 4)).await.unwrap();
    let page = repo.list_by_project(project_a, PageRequest::new(Some(1), Some(2))).await.unwrap();
    assert_eq!(page.total, 3);
    assert_eq!(page.items.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(), ["a", "b"]);

    repo.delete(a.id).await.unwrap();
    assert_eq!(repo.get(a.id).await.unwrap(), None);
}

#[tokio::test]
async fn memory_backend_meets_the_contract() {
    run_contract(&MemoryTodoRepository::default(), Uuid::now_v7(), Uuid::now_v7()).await;
}

#[tokio::test]
async fn psql_backend_meets_the_contract() {
    let Some(t) = TestDb::create().await else { return };
    // Todos need real project rows (foreign key). Inserted as DB models: this test must not
    // reach into another module's internals.
    let mut ids = Vec::new();
    for _ in 0..2 {
        let id = Uuid::now_v7();
        project::ActiveModel {
            id: Set(id),
            owner_id: Set(Uuid::now_v7()),
            name: Set("p".into()),
            description: Set(None),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
            version: Set(1),
        }
        .insert(&t.db)
        .await
        .unwrap();
        ids.push(id);
    }

    let repo = PsqlTodoRepository::new(t.db.clone());
    run_contract(&repo, ids[0], ids[1]).await;

    // Postgres only: the project vanished between the access check and the insert.
    let orphan = todo(Uuid::now_v7(), "orphan", 0);
    assert_eq!(repo.insert(&orphan).await, Err(TodoError::ProjectNotFound));
    t.drop_db().await;
}
