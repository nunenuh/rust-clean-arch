use chrono::{Duration, TimeZone, Utc};
use uuid::Uuid;

use crate::modules::todo::domain::{Todo, TodoError, TodoTitle};

fn todo() -> Todo {
    Todo::new(Uuid::now_v7(), TodoTitle::parse("t").unwrap(), None, Utc.with_ymd_and_hms(2026, 1, 1, 9, 0, 0).unwrap())
}

#[test]
fn title_is_trimmed_and_limited() {
    assert_eq!(TodoTitle::parse(" a ").unwrap().as_str(), "a");
    assert_eq!(TodoTitle::parse(""), Err(TodoError::InvalidTitle));
    assert_eq!(TodoTitle::parse(&"x".repeat(201)), Err(TodoError::InvalidTitle));
}

#[test]
fn start_then_stop_records_both_times() {
    let mut t = todo();
    let start = t.created_at + Duration::minutes(1);
    let stop = start + Duration::minutes(30);

    t.start(start).unwrap();
    assert!(t.is_running());
    t.stop(stop).unwrap();
    assert_eq!((t.started_at, t.ended_at, t.is_running()), (Some(start), Some(stop), false));
}

#[test]
fn cannot_start_twice_or_stop_when_not_running() {
    let mut t = todo();
    assert_eq!(t.stop(t.created_at), Err(TodoError::NotRunning));
    t.start(t.created_at).unwrap();
    assert_eq!(t.start(t.created_at), Err(TodoError::AlreadyStarted));
    t.stop(t.created_at).unwrap();
    assert_eq!(t.stop(t.created_at), Err(TodoError::NotRunning));
    assert_eq!(t.start(t.created_at), Err(TodoError::AlreadyStarted));
}

#[test]
fn done_stops_a_running_timer_and_blocks_further_changes() {
    let mut t = todo();
    let later = t.created_at + Duration::hours(1);
    t.start(t.created_at).unwrap();

    t.mark_done(later).unwrap();
    assert!(t.done);
    assert_eq!(t.ended_at, Some(later));
    assert_eq!(t.mark_done(later), Err(TodoError::AlreadyDone));
    assert_eq!(t.start(later), Err(TodoError::AlreadyDone));
}
