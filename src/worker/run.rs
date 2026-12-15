use std::future::Future;
use std::sync::Arc;
use std::time::Duration as StdDuration;

use chrono::Duration;

use super::{Claimed, HandlerError, Queue, QueueError, Registry};
use crate::shared::domain::Clock;

/// Claims due messages and runs their handlers.
pub struct Worker {
    queue: Arc<dyn Queue>,
    registry: Registry,
    clock: Arc<dyn Clock>,
    batch: u64,
}

/// A claimed row stays locked this long; a worker that dies mid-job frees it after this.
const LOCK_FOR_MINUTES: i64 = 5;

impl Worker {
    pub fn new(queue: Arc<dyn Queue>, registry: Registry, clock: Arc<dyn Clock>, batch: u64) -> Self {
        Self { queue, registry, clock, batch: batch.max(1) }
    }

    /// Poll until `shutdown` resolves. Finishes the batch in hand before stopping.
    pub async fn run(&self, poll: StdDuration, shutdown: impl Future<Output = ()>) {
        tokio::pin!(shutdown);
        let mut tick = tokio::time::interval(poll);
        loop {
            tokio::select! {
                () = &mut shutdown => return,
                _ = tick.tick() => {}
            }
            if let Err(e) = self.schedule_daily().await {
                tracing::error!(error = %e, "schedule daily jobs");
            }
            // Drain what is due, one batch at a time.
            loop {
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
        let claimed = self.queue.claim(self.batch, self.clock.now(), Duration::minutes(LOCK_FOR_MINUTES)).await?;
        let count = claimed.len();
        for message in claimed {
            let outcome = self.dispatch(&message).await;
            let now = self.clock.now();
            match outcome {
                Ok(()) => self.queue.done(message.id, now).await?,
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
                    self.queue.failed(message.id, &e.0, retry_at, now).await?;
                }
            }
        }
        Ok(count)
    }

    /// Enqueue today's run of each daily job; the dedupe key stops a second copy.
    pub async fn schedule_daily(&self) -> Result<(), QueueError> {
        let today = self.clock.now().format("%Y-%m-%d");
        for kind in &self.registry.daily {
            self.queue.schedule(kind, &format!("{kind}:{today}"), self.clock.now()).await?;
        }
        Ok(())
    }

    /// A job runs its one handler. An event runs every subscriber; nobody subscribed is fine.
    async fn dispatch(&self, message: &Claimed) -> Result<(), HandlerError> {
        if message.is_event {
            let subscribers = self.registry.events.get(message.kind.as_str()).map(Vec::as_slice).unwrap_or_default();
            for handler in subscribers {
                handler.handle(&message.payload).await?;
            }
            Ok(())
        } else {
            let handler = self
                .registry
                .jobs
                .get(message.kind.as_str())
                .ok_or_else(|| HandlerError::new(format!("no handler for job kind {}", message.kind)))?;
            handler.handle(&message.payload).await
        }
    }
}

/// Wait before retry `attempt` (1-based): 10s, 20s, 40s, ... capped at one hour.
pub fn backoff(attempt: i32) -> Duration {
    let exp = attempt.clamp(1, 20) - 1;
    Duration::seconds((10_i64 << exp).min(3600))
}
