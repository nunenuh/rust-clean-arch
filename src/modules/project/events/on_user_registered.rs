use std::sync::Arc;

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::modules::project::usecases::CreateInbox;
use crate::shared::domain::Ctx;
use crate::worker::{Handler, HandlerError};

/// Published by `user`. Only the payload is shared, never `user`'s types.
pub const KIND: &str = "user.registered";

#[derive(Deserialize)]
struct Payload {
    user_id: Uuid,
}

pub struct OnUserRegistered(pub Arc<CreateInbox>);

#[async_trait]
impl Handler for OnUserRegistered {
    async fn handle(&self, payload: &Value) -> Result<(), HandlerError> {
        let p = Payload::deserialize(payload).map_err(HandlerError::new)?;
        self.0.execute(&Ctx::system(), p.user_id).await.map_err(HandlerError::new)
    }
}
