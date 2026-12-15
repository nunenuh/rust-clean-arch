use async_trait::async_trait;

use crate::modules::user::domain::{Email, Mailer, UserError};

/// Writes mail to the log instead of sending it. Used when no SMTP server is configured.
pub struct LogMailer;

#[async_trait]
impl Mailer for LogMailer {
    async fn send(&self, to: &Email, subject: &str, _body: &str) -> Result<(), UserError> {
        tracing::info!(to = to.as_str(), subject, "mail not sent: MAIL__SMTP_URL is not set");
        Ok(())
    }
}
