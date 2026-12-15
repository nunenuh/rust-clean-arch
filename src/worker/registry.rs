use std::collections::HashMap;
use std::sync::Arc;

use super::Handler;

/// Which handler runs which kind of message, and which jobs run daily.
#[derive(Default, Clone)]
pub struct Registry {
    pub(super) jobs: HashMap<&'static str, Arc<dyn Handler>>,
    pub(super) events: HashMap<&'static str, Vec<Arc<dyn Handler>>>,
    pub(super) daily: Vec<&'static str>,
}

impl Registry {
    /// The one handler for a job kind. Registering a kind twice is a wiring bug.
    pub fn job(mut self, kind: &'static str, handler: Arc<dyn Handler>) -> Self {
        assert!(self.jobs.insert(kind, handler).is_none(), "job kind {kind} registered twice");
        self
    }

    /// One more subscriber to an event kind.
    pub fn event(mut self, kind: &'static str, handler: Arc<dyn Handler>) -> Self {
        self.events.entry(kind).or_default().push(handler);
        self
    }

    /// Enqueue this job (empty payload) once a day. Its handler is registered with `job`.
    pub fn daily(mut self, kind: &'static str) -> Self {
        self.daily.push(kind);
        self
    }
}

impl Registry {
    /// The handler for a job kind (inputs' tests use this to call their handler).
    pub fn job_handler(&self, kind: &str) -> Option<Arc<dyn Handler>> {
        self.jobs.get(kind).cloned()
    }

    /// Subscribers to an event kind.
    pub fn event_handlers(&self, kind: &str) -> &[Arc<dyn Handler>] {
        self.events.get(kind).map(Vec::as_slice).unwrap_or_default()
    }
}
