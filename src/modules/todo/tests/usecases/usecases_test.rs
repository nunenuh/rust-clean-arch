use std::sync::Arc;

use chrono::Duration;
use uuid::Uuid;

use super::super::fakes::FakeProjects;
use super::super::repositories::todo_memory::MemoryTodoRepository;
use crate::modules::todo::domain::{TodoError, TodoId};
use crate::modules::todo::usecases::{CreateTodoInput, UpdateTodoInput};
use crate::modules::todo::{TodoState, build_with};
use crate::shared::domain::{Ctx, PageRequest};
use crate::shared::tests::fakes::{FixedClock, member_ctx};

struct Setup {
    state: TodoState,
    clock: Arc<FixedClock>,
    me: Ctx,
    project: Uuid,
}

fn setup() -> Setup {
    let projects = Arc::new(FakeProjects::default());
    let clock = Arc::new(FixedClock::at(2026, 1, 1));
    let user = Uuid::now_v7();
    let project = Uuid::now_v7();
    projects.grant(user, project);
    let state = build_with(Arc::new(MemoryTodoRepository::default()), projects, clock.clone());
    Setup { state, clock, me: member_ctx(user), project }
}

fn input(project_id: Uuid, title: &str) -> CreateTodoInput {
    CreateTodoInput { project_id, title: title.into(), description: None }
}

#[tokio::test]
async fn create_in_my_project() {
    let s = setup();
    let t = s.state.create.execute(&s.me, input(s.project, " Buy milk ")).await.unwrap();
    assert_eq!((t.title.as_str(), t.project_id, t.done), ("Buy milk", s.project, false));
}

#[tokio::test]
async fn create_in_someone_elses_project_fails() {
    let s = setup();
    let err = s.state.create.execute(&s.me, input(Uuid::now_v7(), "x")).await;
    assert_eq!(err, Err(TodoError::ProjectNotFound));
}

#[tokio::test]
async fn invalid_title_is_checked_before_anything_else() {
    let s = setup();
    let err = s.state.create.execute(&s.me, input(Uuid::now_v7(), "  ")).await;
    assert_eq!(err, Err(TodoError::InvalidTitle));
}

#[tokio::test]
async fn others_see_not_found() {
    let s = setup();
    let t = s.state.create.execute(&s.me, input(s.project, "mine")).await.unwrap();
    let stranger = member_ctx(Uuid::now_v7());
    assert_eq!(s.state.get.execute(&stranger, t.id).await, Err(TodoError::NotFound));
    assert_eq!(s.state.start.execute(&stranger, t.id).await, Err(TodoError::NotFound));
    assert_eq!(s.state.delete.execute(&stranger, t.id).await, Err(TodoError::NotFound));
}

#[tokio::test]
async fn timer_and_done_flow_uses_the_clock() {
    let s = setup();
    let t = s.state.create.execute(&s.me, input(s.project, "work")).await.unwrap();

    let started = s.state.start.execute(&s.me, t.id).await.unwrap();
    s.clock.advance(Duration::minutes(25));
    let stopped = s.state.stop.execute(&s.me, t.id).await.unwrap();
    assert_eq!(stopped.ended_at.unwrap() - started.started_at.unwrap(), Duration::minutes(25));

    let done = s.state.mark_done.execute(&s.me, t.id).await.unwrap();
    assert!(done.done);
    assert_eq!(s.state.mark_done.execute(&s.me, t.id).await, Err(TodoError::AlreadyDone));
}

#[tokio::test]
async fn update_changes_title_and_clears_description() {
    let s = setup();
    let created = s
        .state
        .create
        .execute(&s.me, CreateTodoInput { project_id: s.project, title: "a".into(), description: Some("d".into()) })
        .await
        .unwrap();
    let input = UpdateTodoInput { id: created.id, title: Some("b".into()), description: Some(None) };
    let t = s.state.update.execute(&s.me, input).await.unwrap();
    assert_eq!((t.title.as_str(), t.description), ("b", None));
}

#[tokio::test]
async fn list_only_for_accessible_project() {
    let s = setup();
    s.state.create.execute(&s.me, input(s.project, "a")).await.unwrap();
    s.state.create.execute(&s.me, input(s.project, "b")).await.unwrap();

    let page = s.state.list.execute(&s.me, s.project, PageRequest::default()).await.unwrap();
    assert_eq!(page.total, 2);
    let err = s.state.list.execute(&s.me, Uuid::now_v7(), PageRequest::default()).await;
    assert_eq!(err, Err(TodoError::ProjectNotFound));
}

#[tokio::test]
async fn unknown_todo_is_not_found() {
    let s = setup();
    assert_eq!(s.state.get.execute(&s.me, TodoId::generate()).await, Err(TodoError::NotFound));
}
