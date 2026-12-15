use super::UserId;

/// Messages `user` saves together with its writes; `app worker` delivers them later
/// (ADR 0019 Events and jobs through a Postgres outbox). The repository turns them into
/// `kind` + JSON; that JSON is the public contract below.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserMessage {
    /// Event `user.registered`, payload `{"user_id": uuid}`. Any module may subscribe.
    /// No email in it: finished messages stay a week, and personal data shouldn't.
    Registered { user_id: UserId },
    /// Job `user.send_welcome_email`, payload `{"user_id": uuid}`.
    SendWelcomeEmail { user_id: UserId },
}
