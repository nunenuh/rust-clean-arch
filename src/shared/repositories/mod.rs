//! Storage shared by several modules' repositories.

mod outbox_psql;

pub use outbox_psql::{MAX_ATTEMPTS, Message, add_messages};
