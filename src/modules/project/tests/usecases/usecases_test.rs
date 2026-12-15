use std::sync::Arc;

use uuid::Uuid;

use crate::modules::project::domain::{ProjectError, ProjectId};
use crate::modules::project::tests::repositories::project_memory::MemoryProjectRepository;
use crate::modules::project::usecases::{CreateProjectInput, UpdateProjectInput};
use crate::modules::project::{ProjectState, build_with};
use crate::shared::domain::{Ctx, PageRequest};
use crate::shared::tests::fakes::{FixedClock, member_ctx};

fn state() -> ProjectState {
    build_with(Arc::new(MemoryProjectRepository::default()), Arc::new(FixedClock::at(2026, 1, 1)))
}

fn input(name: &str) -> CreateProjectInput {
    CreateProjectInput { name: name.into(), description: None }
}

#[tokio::test]
async fn create_sets_owner_from_ctx() {
    let s = state();
    let me = Uuid::now_v7();
    let p = s.create.execute(&member_ctx(me), input(" Home ")).await.unwrap();
    assert_eq!((p.owner_id, p.name.as_str()), (me, "Home"));
}

#[tokio::test]
async fn create_needs_a_user() {
    assert_eq!(state().create.execute(&Ctx::system(), input("x")).await, Err(ProjectError::NotAllowed));
}

#[tokio::test]
async fn create_rejects_invalid_name() {
    let err = state().create.execute(&member_ctx(Uuid::now_v7()), input(" ")).await;
    assert_eq!(err, Err(ProjectError::InvalidName));
}

#[tokio::test]
async fn others_cannot_get_update_or_delete() {
    let s = state();
    let p = s.create.execute(&member_ctx(Uuid::now_v7()), input("mine")).await.unwrap();
    let stranger = member_ctx(Uuid::now_v7());

    assert_eq!(s.get.execute(&stranger, p.id).await, Err(ProjectError::NotFound));
    let update = UpdateProjectInput { id: p.id, name: Some("x".into()), description: None };
    assert_eq!(s.update.execute(&stranger, update).await, Err(ProjectError::NotFound));
    assert_eq!(s.delete.execute(&stranger, p.id).await, Err(ProjectError::NotFound));
}

#[tokio::test]
async fn owner_updates_and_deletes() {
    let s = state();
    let me = member_ctx(Uuid::now_v7());
    let p = s.create.execute(&me, input("old")).await.unwrap();

    let update = UpdateProjectInput { id: p.id, name: Some("new".into()), description: Some(Some("d".into())) };
    let updated = s.update.execute(&me, update).await.unwrap();
    assert_eq!((updated.name.as_str(), updated.description.as_deref()), ("new", Some("d")));

    s.delete.execute(&me, p.id).await.unwrap();
    assert_eq!(s.get.execute(&me, p.id).await, Err(ProjectError::NotFound));
}

#[tokio::test]
async fn list_returns_only_my_projects() {
    let s = state();
    let me = member_ctx(Uuid::now_v7());
    s.create.execute(&me, input("a")).await.unwrap();
    s.create.execute(&me, input("b")).await.unwrap();
    s.create.execute(&member_ctx(Uuid::now_v7()), input("theirs")).await.unwrap();

    let page = s.list.execute(&me, PageRequest::default()).await.unwrap();
    assert_eq!(page.total, 2);
}

#[tokio::test]
async fn unknown_id_is_not_found() {
    let err = state().get.execute(&member_ctx(Uuid::now_v7()), ProjectId::generate()).await;
    assert_eq!(err, Err(ProjectError::NotFound));
}

#[tokio::test]
async fn inbox_is_created_once_however_often_the_event_arrives() {
    let s = state();
    let user = Uuid::now_v7();
    s.create_inbox.execute(&Ctx::system(), user).await.unwrap();
    s.create_inbox.execute(&Ctx::system(), user).await.unwrap();

    let page = s.list.execute(&member_ctx(user), PageRequest::default()).await.unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].name.as_str(), "Inbox");
    assert_eq!(page.items[0].id, ProjectId::inbox_of(user));
}

#[tokio::test]
async fn only_the_app_creates_inboxes() {
    let me = Uuid::now_v7();
    assert_eq!(state().create_inbox.execute(&member_ctx(me), me).await, Err(ProjectError::NotAllowed));
}

#[tokio::test]
async fn an_update_that_changes_nothing_writes_nothing() {
    let s = state();
    let me = member_ctx(Uuid::now_v7());
    let p = s.create.execute(&me, input("same")).await.unwrap();
    let update = UpdateProjectInput { id: p.id, name: Some("same".into()), description: None };
    let after = s.update.execute(&me, update).await.unwrap();
    assert_eq!((after.version, after.updated_at), (p.version, p.updated_at));
}
