use chrono::{DateTime, Utc};
use sea_orm::{ConnectionTrait, DbErr, EntityTrait, Set};
use serde_json::Value;
use uuid::Uuid;

use crate::dbase::psql::models::job;

/// How often a message is tried before it is marked dead.
pub const MAX_ATTEMPTS: i32 = 5;

/// A job or event to save together with the writes that cause it
/// (ADR 0019 Events and jobs through a Postgres outbox). Built by module repositories
/// from their domain messages; delivered later by `app worker`.
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub kind: &'static str,
    pub is_event: bool,
    pub payload: Value,
}

impl Message {
    /// A fact other modules may react to: `<module>.<past_tense>`.
    pub fn event(kind: &'static str, payload: Value) -> Self {
        Self { kind, is_event: true, payload }
    }

    /// Work for exactly one handler: `<module>.<verb_noun>`.
    pub fn job(kind: &'static str, payload: Value) -> Self {
        Self { kind, is_event: false, payload }
    }
}

/// Insert messages on `conn`: pass the transaction that holds the other writes.
pub async fn add_messages(conn: &impl ConnectionTrait, messages: &[Message], now: DateTime<Utc>) -> Result<(), DbErr> {
    if messages.is_empty() {
        return Ok(());
    }
    let rows = messages.iter().map(|m| job::ActiveModel {
        id: Set(Uuid::now_v7()),
        kind: Set(m.kind.to_owned()),
        is_event: Set(m.is_event),
        payload: Set(m.payload.clone()),
        status: Set("pending".to_owned()),
        attempts: Set(0),
        max_attempts: Set(MAX_ATTEMPTS),
        run_at: Set(now),
        locked_until: Set(None),
        last_error: Set(None),
        dedupe_key: Set(None),
        created_at: Set(now),
        updated_at: Set(now),
    });
    job::Entity::insert_many(rows).exec(conn).await?;
    Ok(())
}
