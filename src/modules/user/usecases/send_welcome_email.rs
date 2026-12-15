use std::sync::Arc;

use crate::modules::user::domain::{Mailer, UserError, UserId, UserRepository, can_manage_users};
use crate::shared::domain::Ctx;

/// Runs from the `user.send_welcome_email` job, after the user is committed.
///
/// A retry after a crash may send it twice; a duplicate welcome email is harmless
/// (ADR 0009 Idempotent async inputs). A user deleted since then gets nothing.
pub struct SendWelcomeEmail {
    users: Arc<dyn UserRepository>,
    mailer: Arc<dyn Mailer>,
}

impl SendWelcomeEmail {
    pub fn new(users: Arc<dyn UserRepository>, mailer: Arc<dyn Mailer>) -> Self {
        Self { users, mailer }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, id: UserId) -> Result<(), UserError> {
        can_manage_users(ctx)?;
        let Some(user) = self.users.get(id).await? else { return Ok(()) };
        // 6. after commit: the network call
        let body = format!("Welcome!\n\nYour account {} is ready. Log in any time.\n", user.email.as_str());
        self.mailer.send(&user.email, "Welcome", &body).await
    }
}
