use chrono::{DateTime, SubsecRound, Utc};

use crate::shared::domain::Clock;

/// The real clock.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    /// Cut to microseconds, what Postgres stores, so a value returned on create equals the one read back.
    fn now(&self) -> DateTime<Utc> {
        Utc::now().trunc_subsecs(6)
    }
}
