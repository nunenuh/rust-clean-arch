use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::shared::domain::Clock;
use crate::shared::tests::fakes::FixedClock;
use crate::worker::{Claimed, Handler, HandlerError, Queue, QueueError, Registry, Worker, backoff};

/// What the worker told the queue.
#[derive(Debug, Clone, PartialEq)]
enum Outcome {
    Done(Uuid),
    Retry(Uuid, String, DateTime<Utc>),
    Dead(Uuid, String),
    Scheduled(String),
    Purged,
}

#[derive(Default)]
struct FakeQueue {
    waiting: Mutex<Vec<Claimed>>,
    outcomes: Mutex<Vec<Outcome>>,
}

impl FakeQueue {
    fn push(&self, kind: &str, is_event: bool, attempts: i32) -> Uuid {
        let id = Uuid::now_v7();
        let claimed = Claimed { id, kind: kind.into(), is_event, payload: json!({}), attempts, max_attempts: 3 };
        self.waiting.lock().unwrap().push(claimed);
        id
    }
}

#[async_trait]
impl Queue for FakeQueue {
    async fn claim(&self, limit: u64, _now: DateTime<Utc>, _lock: Duration) -> Result<Vec<Claimed>, QueueError> {
        let mut waiting = self.waiting.lock().unwrap();
        let n = waiting.len().min(limit as usize);
        Ok(waiting.drain(..n).collect())
    }

    async fn done(&self, message: &Claimed, _now: DateTime<Utc>) -> Result<(), QueueError> {
        self.outcomes.lock().unwrap().push(Outcome::Done(message.id));
        Ok(())
    }

    async fn failed(
        &self,
        message: &Claimed,
        error: &str,
        retry_at: Option<DateTime<Utc>>,
        _now: DateTime<Utc>,
    ) -> Result<(), QueueError> {
        let outcome = match retry_at {
            Some(at) => Outcome::Retry(message.id, error.into(), at),
            None => Outcome::Dead(message.id, error.into()),
        };
        self.outcomes.lock().unwrap().push(outcome);
        Ok(())
    }

    async fn schedule(&self, _kind: &str, dedupe_key: &str, _now: DateTime<Utc>) -> Result<(), QueueError> {
        self.outcomes.lock().unwrap().push(Outcome::Scheduled(dedupe_key.into()));
        Ok(())
    }

    async fn purge_done(&self, _before: DateTime<Utc>) -> Result<u64, QueueError> {
        self.outcomes.lock().unwrap().push(Outcome::Purged);
        Ok(0)
    }
}

/// Panics on every call.
struct Panics;

#[async_trait]
impl Handler for Panics {
    async fn handle(&self, _payload: &Value) -> Result<(), HandlerError> {
        panic!("handler bug")
    }
}

/// Counts calls; fails when told to.
struct Probe {
    calls: Mutex<u32>,
    fail: bool,
}

impl Probe {
    fn new(fail: bool) -> Arc<Self> {
        Arc::new(Self { calls: Mutex::new(0), fail })
    }
    fn calls(&self) -> u32 {
        *self.calls.lock().unwrap()
    }
}

#[async_trait]
impl Handler for Probe {
    async fn handle(&self, _payload: &Value) -> Result<(), HandlerError> {
        *self.calls.lock().unwrap() += 1;
        if self.fail { Err(HandlerError::new("boom")) } else { Ok(()) }
    }
}

fn worker(queue: Arc<FakeQueue>, registry: Registry, clock: Arc<FixedClock>) -> Worker {
    Worker::new(queue, registry, clock, 10)
}

#[tokio::test]
async fn a_job_runs_its_handler_and_is_marked_done() {
    let (queue, ok) = (Arc::new(FakeQueue::default()), Probe::new(false));
    let id = queue.push("m.do_it", false, 1);
    let w = worker(queue.clone(), Registry::default().job("m.do_it", ok.clone()), Arc::new(FixedClock::at(2026, 1, 1)));

    assert_eq!(w.run_once().await.unwrap(), 1);
    assert_eq!((ok.calls(), queue.outcomes.lock().unwrap().clone()), (1, vec![Outcome::Done(id)]));
}

#[tokio::test]
async fn an_event_runs_every_subscriber_and_nobody_listening_is_fine() {
    let queue = Arc::new(FakeQueue::default());
    let (a, b) = (Probe::new(false), Probe::new(false));
    let heard = queue.push("m.happened", true, 1);
    let unheard = queue.push("m.nobody_cares", true, 1);
    let registry = Registry::default().event("m.happened", a.clone()).event("m.happened", b.clone());
    worker(queue.clone(), registry, Arc::new(FixedClock::at(2026, 1, 1))).run_once().await.unwrap();

    assert_eq!((a.calls(), b.calls()), (1, 1));
    assert_eq!(*queue.outcomes.lock().unwrap(), [Outcome::Done(heard), Outcome::Done(unheard)]);
}

#[tokio::test]
async fn a_failure_retries_with_backoff_then_goes_dead() {
    let clock = Arc::new(FixedClock::at(2026, 1, 1));
    let queue = Arc::new(FakeQueue::default());
    let first = queue.push("m.flaky", false, 1);
    let last = queue.push("m.flaky", false, 3); // max_attempts is 3
    let w = worker(queue.clone(), Registry::default().job("m.flaky", Probe::new(true)), clock.clone());
    w.run_once().await.unwrap();

    assert_eq!(
        *queue.outcomes.lock().unwrap(),
        [Outcome::Retry(first, "boom".into(), clock.now() + backoff(1)), Outcome::Dead(last, "boom".into())]
    );
}

#[tokio::test]
async fn a_job_nobody_handles_fails() {
    let queue = Arc::new(FakeQueue::default());
    let id = queue.push("m.unknown", false, 3);
    worker(queue.clone(), Registry::default(), Arc::new(FixedClock::at(2026, 1, 1))).run_once().await.unwrap();
    assert_eq!(*queue.outcomes.lock().unwrap(), [Outcome::Dead(id, "no handler for job kind m.unknown".into())]);
}

#[tokio::test]
async fn daily_jobs_and_the_purge_run_once_a_day() {
    let queue = Arc::new(FakeQueue::default());
    let registry = Registry::default().job("m.sweep", Probe::new(false)).daily("m.sweep");
    let w = worker(queue.clone(), registry, Arc::new(FixedClock::at(2026, 3, 4)));
    w.daily().await;
    w.daily().await; // same day: nothing more
    assert_eq!(*queue.outcomes.lock().unwrap(), [Outcome::Scheduled("m.sweep:2026-03-04".into()), Outcome::Purged]);
}

#[tokio::test]
async fn a_panicking_handler_is_a_failure_not_a_crash() {
    let queue = Arc::new(FakeQueue::default());
    let id = queue.push("m.buggy", false, 3);
    worker(queue.clone(), Registry::default().job("m.buggy", Arc::new(Panics)), Arc::new(FixedClock::at(2026, 1, 1)))
        .run_once()
        .await
        .unwrap();
    let outcomes = queue.outcomes.lock().unwrap().clone();
    assert!(matches!(&outcomes[..], [Outcome::Dead(got, e)] if *got == id && e.starts_with("handler panicked")));
}

#[tokio::test]
async fn a_failing_subscriber_does_not_stop_the_others() {
    let queue = Arc::new(FakeQueue::default());
    let (bad, good) = (Probe::new(true), Probe::new(false));
    let id = queue.push("m.happened", true, 1);
    let registry = Registry::default().event("m.happened", bad.clone()).event("m.happened", good.clone());
    let clock = Arc::new(FixedClock::at(2026, 1, 1));
    worker(queue.clone(), registry, clock.clone()).run_once().await.unwrap();

    assert_eq!((bad.calls(), good.calls()), (1, 1));
    assert_eq!(*queue.outcomes.lock().unwrap(), [Outcome::Retry(id, "boom".into(), clock.now() + backoff(1))]);
}

#[test]
fn backoff_doubles_and_caps_at_an_hour() {
    assert_eq!([1, 2, 3].map(|a| backoff(a).num_seconds()), [10, 20, 40]);
    assert_eq!(backoff(50).num_seconds(), 3600);
}
