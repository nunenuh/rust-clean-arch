use std::sync::Arc;

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::modules::user::domain::UserId;
use crate::modules::user::usecases::SendWelcomeEmail;
use crate::shared::domain::Ctx;
use crate::worker::{Handler, HandlerError};

pub const KIND: &str = "user.send_welcome_email";

#[derive(Deserialize)]
struct Payload {
    user_id: Uuid,
}

pub struct SendWelcomeEmailJob(pub Arc<SendWelcomeEmail>);

#[async_trait]
impl Handler for SendWelcomeEmailJob {
    async fn handle(&self, payload: &Value) -> Result<(), HandlerError> {
        let p = Payload::deserialize(payload).map_err(HandlerError::new)?;
        self.0.execute(&Ctx::system(), UserId(p.user_id)).await.map_err(HandlerError::new)
    }
}
