use async_trait::async_trait;
use lettre::message::Mailbox;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use secrecy::{ExposeSecret, SecretString};

use crate::modules::user::domain::{Email, Mailer, UserError};

/// SMTP over rustls (`lettre`). `MAIL__SMTP_URL` like `smtps://user:pass@smtp.example.com:465`.
pub struct SmtpMailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
}

impl SmtpMailer {
    /// Checks the URL and sender only; connects on the first send. Refuses plaintext SMTP:
    /// use `smtps://` or `smtp://...?tls=required` (STARTTLS), so the password never travels in clear.
    pub fn new(url: &SecretString, from: &str) -> Result<Self, String> {
        let raw = url.expose_secret();
        if !(raw.starts_with("smtps://") || raw.contains("tls=required")) {
            return Err("MAIL__SMTP_URL must use smtps:// or ?tls=required".into());
        }
        let transport = AsyncSmtpTransport::<Tokio1Executor>::from_url(url.expose_secret())
            .map_err(|e| format!("invalid SMTP URL: {e}"))?
            .build();
        let from = from.parse().map_err(|e| format!("invalid sender {from:?}: {e}"))?;
        Ok(Self { transport, from })
    }
}

#[async_trait]
impl Mailer for SmtpMailer {
    async fn send(&self, to: &Email, subject: &str, body: &str) -> Result<(), UserError> {
        let to: Mailbox = to.as_str().parse().map_err(|e| failed("recipient", e))?;
        let message = Message::builder()
            .from(self.from.clone())
            .to(to)
            .subject(subject)
            .body(body.to_owned())
            .map_err(|e| failed("build", e))?;
        self.transport.send(message).await.map_err(|e| failed("send", e))?;
        Ok(())
    }
}

fn failed(what: &str, e: impl std::fmt::Display) -> UserError {
    tracing::error!(error = %e, "smtp {what} failed");
    UserError::Unavailable
}
