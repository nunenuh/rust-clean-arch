//! HTTP plumbing shared by every module's `apiv1/`. Never used by core.

pub mod error;
pub mod extractors;
pub mod middleware;
pub mod openapi;
pub mod response;
pub mod router;
pub mod serde;

pub use error::ApiError;
pub use response::{Envelope, ListEnvelope};

/// Unit tests
#[cfg(test)]
mod tests;
