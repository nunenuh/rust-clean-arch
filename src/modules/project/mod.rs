//! Tier: Standard. Projects owned by a user; todos belong to a project.

use std::sync::Arc;

use crate::shared::Deps;

pub mod apiv1;
pub mod domain;
pub mod events;
mod repositories;
pub mod usecases;

/// Everything `project`'s inputs (and other modules) need, built once at startup.
#[derive(Clone)]
pub struct ProjectState {
    pub create: Arc<usecases::CreateProject>,
    pub get: Arc<usecases::GetProject>,
    pub list: Arc<usecases::ListProjects>,
    pub update: Arc<usecases::UpdateProject>,
    pub delete: Arc<usecases::DeleteProject>,
    pub create_inbox: Arc<usecases::CreateInbox>,
}

pub fn build(deps: &Deps) -> ProjectState {
    let repo: Arc<dyn domain::ProjectRepository> =
        Arc::new(repositories::PsqlProjectRepository::new(deps.psql.clone()));
    build_with(repo, deps.clock.clone())
}

/// Same as `build`, with the repository chosen by the caller (tests use the in-memory one).
pub(crate) fn build_with(
    repo: Arc<dyn domain::ProjectRepository>,
    clock: Arc<dyn crate::shared::domain::Clock>,
) -> ProjectState {
    ProjectState {
        create: Arc::new(usecases::CreateProject::new(repo.clone(), clock.clone())),
        get: Arc::new(usecases::GetProject::new(repo.clone())),
        list: Arc::new(usecases::ListProjects::new(repo.clone())),
        update: Arc::new(usecases::UpdateProject::new(repo.clone(), clock.clone())),
        create_inbox: Arc::new(usecases::CreateInbox::new(repo.clone(), clock)),
        delete: Arc::new(usecases::DeleteProject::new(repo)),
    }
}

/// Unit tests
#[cfg(test)]
pub(crate) mod tests;
