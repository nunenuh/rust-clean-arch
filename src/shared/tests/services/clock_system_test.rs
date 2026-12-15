use chrono::Timelike;

use crate::shared::domain::Clock;
use crate::shared::services::SystemClock;

#[test]
fn now_has_microsecond_precision_like_postgres() {
    assert_eq!(SystemClock.now().nanosecond() % 1_000, 0);
}
