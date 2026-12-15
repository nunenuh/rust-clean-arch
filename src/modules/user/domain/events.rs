use super::{Email, UserId};

/// Messages `user` saves together with its writes; `app worker` delivers them later
/// (ADR 0019 Events and jobs through a Postgres outbox). The repository turns them into
/// `kind` + JSON; that JSON is the public contract below.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserMessage {
    /// Event `user.registered`, payload `{"user_id": uuid, "email": string}`. Any module may subscribe.
    Registered { user_id: UserId, email: Email },
    /// Job `user.send_welcome_email`, payload `{"user_id": uuid}`.
    SendWelcomeEmail { user_id: UserId },
}
