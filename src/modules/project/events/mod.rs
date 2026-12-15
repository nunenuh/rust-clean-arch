//! Async input: events from other modules that `project` reacts to
//! (ADR 0019 Events and jobs through a Postgres outbox).

use std::sync::Arc;

use super::ProjectState;
use crate::worker::Registry;

mod on_user_registered;

pub fn register(registry: Registry, state: &ProjectState) -> Registry {
    registry.event(on_user_registered::KIND, Arc::new(on_user_registered::OnUserRegistered(state.create_inbox.clone())))
}
