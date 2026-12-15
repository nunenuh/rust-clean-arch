use std::sync::Arc;

use async_trait::async_trait;
use serde_json::Value;

use crate::modules::auth::usecases::PurgeDeadTokens;
use crate::shared::domain::Ctx;
use crate::worker::{Handler, HandlerError};

/// Scheduled daily (no payload).
pub const KIND: &str = "auth.purge_refresh_tokens";

pub struct PurgeJob(pub Arc<PurgeDeadTokens>);

#[async_trait]
impl Handler for PurgeJob {
    async fn handle(&self, _payload: &Value) -> Result<(), HandlerError> {
        self.0.execute(&Ctx::system()).await.map(drop).map_err(HandlerError::new)
    }
}
