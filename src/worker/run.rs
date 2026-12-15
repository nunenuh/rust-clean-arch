use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration as StdDuration;

use chrono::{Duration, NaiveDate};

use super::{Claimed, Handler, HandlerError, Queue, QueueError, Registry};
use crate::shared::domain::Clock;

/// One handler run may take this long; then it counts as failed.
const HANDLER_TIMEOUT_SECS: i64 = 60;
/// Finished messages are deleted after this many days.
const KEEP_DONE_DAYS: i64 = 7;

/// Claims due messages and runs their handlers.
pub struct Worker {
    queue: Arc<dyn Queue>,
    registry: Registry,
    clock: Arc<dyn Clock>,
    batch: u64,
    /// The day daily jobs and the purge last ran, so they run once a day, not on every poll.
    last_daily: Mutex<Option<NaiveDate>>,
}

impl Worker {
    pub fn new(queue: Arc<dyn Queue>, registry: Registry, clock: Arc<dyn Clock>, batch: u64) -> Self {
        Self { queue, registry, clock, batch: batch.max(1), last_daily: Mutex::new(None) }
    }

    /// A claimed batch stays locked until every handler in it could have timed out, plus a margin,
    /// so no other worker takes a message this one still holds.
    fn lock_for(&self) -> Duration {
        Duration::seconds(HANDLER_TIMEOUT_SECS * (self.batch as i64 + 1))
    }

    /// Poll until `shutdown` resolves. Stops between batches, never inside one.
    pub async fn run(&self, poll: StdDuration, shutdown: impl Future<Output = ()>) {
        tokio::pin!(shutdown);
        let mut tick = tokio::time::interval(poll);
        loop {
            tokio::select! {
                () = &mut shutdown => return,
                _ = tick.tick() => {}
            }
            self.daily().await;
            // Drain what is due, one batch at a time, checking for shutdown between batches.
            loop {
                tokio::select! {
                    biased;
                    () = &mut shutdown => return,
                    () = std::future::ready(()) => {}
                }
                match self.run_once().await {
                    Ok(n) if n as u64 == self.batch => continue,
                    Ok(_) => break,
                    Err(e) => {
                        tracing::error!(error = %e, "worker batch");
                        break;
                    }
                }
            }
        }
    }

    /// Claim one batch and handle it. Returns how many messages were claimed.
    pub async fn run_once(&self) -> Result<usize, QueueError> {
        let claimed = self.queue.claim(self.batch, self.clock.now(), self.lock_for()).await?;
        let count = claimed.len();
        for message in claimed {
            let outcome = self.dispatch(&message).await;
            // A failure to record one outcome must not strand the rest of the batch: log and go on.
            // The row's lock runs out and it is delivered again (at-least-once).
            if let Err(e) = self.record(&message, outcome).await {
                tracing::error!(kind = %message.kind, error = %e, "could not record job outcome");
            }
        }
        Ok(count)
    }

    async fn record(&self, message: &Claimed, outcome: Result<(), HandlerError>) -> Result<(), QueueError> {
        let now = self.clock.now();
        match outcome {
            Ok(()) => self.queue.done(message, now).await,
            Err(e) => {
                let retry_at = (message.attempts < message.max_attempts).then(|| now + backoff(message.attempts));
                match retry_at {
                    Some(_) => {
                        tracing::warn!(kind = %message.kind, attempts = message.attempts, error = %e, "job failed; will retry")
                    }
                    None => {
                        tracing::error!(kind = %message.kind, attempts = message.attempts, error = %e, "job failed; marked dead")
                    }
                }
                self.queue.failed(message, &e.0, retry_at, now).await
            }
        }
    }

    /// Once a day: enqueue each daily job (the dedupe key stops a second copy across workers)
    /// and delete finished messages older than a week.
    pub async fn daily(&self) {
        let now = self.clock.now();
        let today = now.date_naive();
        if *self.last_daily.lock().unwrap() == Some(today) {
            return;
        }
        let mut ok = true;
        for kind in &self.registry.daily {
            if let Err(e) = self.queue.schedule(kind, &format!("{kind}:{today}"), now).await {
                tracing::error!(kind, error = %e, "schedule daily job");
                ok = false;
            }
        }
        match self.queue.purge_done(now - Duration::days(KEEP_DONE_DAYS)).await {
            Ok(n) => tracing::info!(deleted = n, "purged finished jobs"),
            Err(e) => {
                tracing::error!(error = %e, "purge finished jobs");
                ok = false;
            }
        }
        if ok {
            *self.last_daily.lock().unwrap() = Some(today);
        }
    }

    /// A job runs its one handler. An event runs every subscriber, even after one fails, and fails
    /// if any did. Nobody subscribed is fine.
    async fn dispatch(&self, message: &Claimed) -> Result<(), HandlerError> {
        if message.is_event {
            let mut errors = Vec::new();
            for handler in self.registry.event_handlers(&message.kind) {
                if let Err(e) = run_guarded(handler.clone(), message).await {
                    errors.push(e.0);
                }
            }
            if errors.is_empty() { Ok(()) } else { Err(HandlerError(errors.join("; "))) }
        } else {
            let handler = self
                .registry
                .job_handler(&message.kind)
                .ok_or_else(|| HandlerError::new(format!("no handler for job kind {}", message.kind)))?;
            run_guarded(handler, message).await
        }
    }
}

/// Runs a handler on its own task with a time limit: a panic or a hang becomes a failure
/// instead of taking the worker down or holding the batch.
async fn run_guarded(handler: Arc<dyn Handler>, message: &Claimed) -> Result<(), HandlerError> {
    let payload = message.payload.clone();
    let task = tokio::spawn(async move { handler.handle(&payload).await });
    let limit = StdDuration::from_secs(HANDLER_TIMEOUT_SECS as u64);
    match tokio::time::timeout(limit, task).await {
        Ok(Ok(result)) => result,
        Ok(Err(join)) => Err(HandlerError::new(format!("handler panicked: {join}"))),
        Err(_) => Err(HandlerError::new(format!("handler timed out after {HANDLER_TIMEOUT_SECS}s"))),
    }
}

/// Wait before retry `attempt` (1-based): 10s, 20s, 40s, ... capped at one hour.
pub fn backoff(attempt: i32) -> Duration {
    let exp = attempt.clamp(1, 20) - 1;
    Duration::seconds((10_i64 << exp).min(3600))
}
