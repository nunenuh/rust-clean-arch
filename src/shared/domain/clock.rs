use chrono::{DateTime, Utc};

/// Gives "now". Core never calls `Utc::now()` directly, so tests can fix time.
pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}
