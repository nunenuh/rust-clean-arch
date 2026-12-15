//! Async input: jobs the worker runs for `user` (ADR 0019 Events and jobs through a Postgres outbox).

use std::sync::Arc;

use super::UserState;
use crate::worker::Registry;

mod send_welcome_email;

pub fn register(registry: Registry, state: &UserState) -> Registry {
    registry.job(
        send_welcome_email::KIND,
        Arc::new(send_welcome_email::SendWelcomeEmailJob(state.send_welcome_email.clone())),
    )
}
