//! Storage shared by several modules' repositories.

mod outbox_psql;

pub use outbox_psql::{Message, add_messages};
