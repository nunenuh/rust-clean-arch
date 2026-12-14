use std::sync::Mutex;

use chrono::{DateTime, TimeZone, Utc};
use uuid::Uuid;

use crate::shared::domain::{Actor, Clock, Ctx, RequestId, Role};

/// A clock that returns a fixed time, moved by tests when needed.
pub(crate) struct FixedClock(Mutex<DateTime<Utc>>);

impl FixedClock {
    pub(crate) fn at(year: i32, month: u32, day: u32) -> Self {
        Self(Mutex::new(Utc.with_ymd_and_hms(year, month, day, 9, 0, 0).unwrap()))
    }

    pub(crate) fn advance(&self, by: chrono::Duration) {
        let mut now = self.0.lock().unwrap();
        *now += by;
    }
}

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

/// A member user's context.
pub(crate) fn member_ctx(id: Uuid) -> Ctx {
    Ctx::new(Actor::User { id, role: Role::Member }, RequestId("test".into()))
}

/// An admin user's context.
pub(crate) fn admin_ctx(id: Uuid) -> Ctx {
    Ctx::new(Actor::User { id, role: Role::Admin }, RequestId("test".into()))
}
