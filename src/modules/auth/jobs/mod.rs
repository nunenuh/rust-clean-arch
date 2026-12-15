//! Async input: jobs the worker runs for `auth` (ADR 0019 Events and jobs through a Postgres outbox).

use std::sync::Arc;

use super::AuthState;
use crate::worker::Registry;

mod purge_refresh_tokens;

pub fn register(registry: Registry, state: &AuthState) -> Registry {
    registry
        .job(purge_refresh_tokens::KIND, Arc::new(purge_refresh_tokens::PurgeJob(state.purge.clone())))
        .daily(purge_refresh_tokens::KIND)
}
