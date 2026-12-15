use std::sync::Arc;

use super::domain::{DatabasePing, HealthReport, Status};
use crate::shared::domain::Ctx;

pub struct CheckHealth {
    db: Arc<dyn DatabasePing>,
}

impl CheckHealth {
    pub fn new(db: Arc<dyn DatabasePing>) -> Self {
        Self { db }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx) -> HealthReport {
        let database = if self.db.ping().await { Status::Up } else { Status::Down };
        HealthReport { database }
    }
}
