//! Tier: Standard. Todos inside a project, with a start/stop timer and done flag.
//! Needs `project` only through its own `ProjectLookup` trait (ADR 0006 Calls between modules).

use std::sync::Arc;

use crate::modules::project::ProjectState;
use crate::shared::Deps;
use crate::shared::domain::Clock;

pub mod apiv1;
pub mod domain;
mod repositories;
mod services;
pub mod usecases;

#[derive(Clone)]
pub struct TodoState {
    pub create: Arc<usecases::CreateTodo>,
    pub get: Arc<usecases::GetTodo>,
    pub list: Arc<usecases::ListTodos>,
    pub update: Arc<usecases::UpdateTodo>,
    pub delete: Arc<usecases::DeleteTodo>,
    pub mark_done: Arc<usecases::MarkTodoDone>,
    pub start: Arc<usecases::StartTodo>,
    pub stop: Arc<usecases::StopTodo>,
}

pub fn build(deps: &Deps, project: &ProjectState) -> TodoState {
    let repo: Arc<dyn domain::TodoRepository> = Arc::new(repositories::PsqlTodoRepository::new(deps.psql.clone()));
    let projects: Arc<dyn domain::ProjectLookup> = Arc::new(services::ProjectLookupAdapter::new(project.get.clone()));
    build_with(repo, projects, deps.clock.clone())
}

/// Same as `build`, with outputs chosen by the caller (tests use fakes).
pub(crate) fn build_with(
    todos: Arc<dyn domain::TodoRepository>,
    projects: Arc<dyn domain::ProjectLookup>,
    clock: Arc<dyn Clock>,
) -> TodoState {
    use usecases::*;
    TodoState {
        create: Arc::new(CreateTodo::new(todos.clone(), projects.clone(), clock.clone())),
        get: Arc::new(GetTodo::new(todos.clone(), projects.clone())),
        list: Arc::new(ListTodos::new(todos.clone(), projects.clone())),
        update: Arc::new(UpdateTodo::new(todos.clone(), projects.clone(), clock.clone())),
        delete: Arc::new(DeleteTodo::new(todos.clone(), projects.clone())),
        mark_done: Arc::new(MarkTodoDone::new(todos.clone(), projects.clone(), clock.clone())),
        start: Arc::new(StartTodo::new(todos.clone(), projects.clone(), clock.clone())),
        stop: Arc::new(StopTodo::new(todos, projects, clock)),
    }
}

/// Unit tests
#[cfg(test)]
mod tests;
