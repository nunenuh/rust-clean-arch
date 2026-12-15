use std::fmt;

use uuid::Uuid;

/// Who is calling and which request this is. First argument of every usecase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ctx {
    pub actor: Actor,
    pub request_id: RequestId,
}

impl Ctx {
    pub fn new(actor: Actor, request_id: RequestId) -> Self {
        Self { actor, request_id }
    }

    /// For jobs, CLI commands and events.
    pub fn system() -> Self {
        Self::new(Actor::System, RequestId::generate())
    }

    /// The calling user's id, if the caller is a user or an agent acting for one.
    pub fn user_id(&self) -> Option<Uuid> {
        match &self.actor {
            Actor::User { id, .. } | Actor::Agent { id, .. } => Some(*id),
            Actor::System | Actor::Anonymous => None,
        }
    }

    pub fn is_admin(&self) -> bool {
        matches!(&self.actor, Actor::User { role: Role::Admin, .. } | Actor::Agent { role: Role::Admin, .. })
            || matches!(self.actor, Actor::System)
    }
}

/// Who is calling, independent of how they called (HTTP, CLI, MCP, job).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Actor {
    /// A logged-in user (HTTP with JWT).
    User { id: Uuid, role: Role },
    /// An AI agent acting for a user (MCP token).
    Agent { id: Uuid, role: Role },
    /// The app itself (jobs, CLI, events).
    System,
    /// Not logged in (public routes).
    Anonymous,
}

/// Log form: `user:<id>`, `agent:<id>`, `system`, `anonymous`. Ids only, never names or emails.
impl fmt::Display for Actor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::User { id, .. } => write!(f, "user:{id}"),
            Self::Agent { id, .. } => write!(f, "agent:{id}"),
            Self::System => f.write_str("system"),
            Self::Anonymous => f.write_str("anonymous"),
        }
    }
}

/// App-wide roles. Shared because every module's policies read them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Member,
    Admin,
}

impl Role {
    /// The stable text form used in tokens and storage.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Member => "member",
            Self::Admin => "admin",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "member" => Some(Self::Member),
            "admin" => Some(Self::Admin),
            _ => None,
        }
    }
}

/// Ties logs of one request together across layers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestId(pub String);

impl RequestId {
    pub fn generate() -> Self {
        Self(Uuid::now_v7().to_string())
    }
}

impl fmt::Display for RequestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
