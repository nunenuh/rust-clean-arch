//! `app worker`: delivers jobs and events from the outbox (ADR 0019 Events and jobs through a
//! Postgres outbox). Root plumbing for modules' `jobs/` and `events/` inputs, like `http/` is for
//! `apiv1/`. No business logic.

mod handler;
mod queue;
mod queue_psql;
mod registry;
mod run;

pub use handler::{Handler, HandlerError};
pub use queue::{Claimed, Queue, QueueError};
pub use queue_psql::PsqlQueue;
pub use registry::Registry;
pub use run::{Worker, backoff};

use crate::modules::{auth, project, user};
use crate::startup::AppState;

/// Every module's job and event handlers. One line per module that has async inputs.
pub fn registry(state: &AppState) -> Registry {
    let registry = Registry::default();
    let registry = user::jobs::register(registry, &state.user);
    let registry = auth::jobs::register(registry, &state.auth);
    project::events::register(registry, &state.project)
}

/// Unit tests
#[cfg(test)]
mod tests;
