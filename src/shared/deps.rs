use std::sync::Arc;

use sea_orm::DatabaseConnection;

use crate::platform::Config;
use crate::shared::domain::{Clock, TokenVerifier};

/// What startup gives every module's `build()`.
///
/// Lives in `shared/` (not `startup.rs`) so modules never import startup.
#[derive(Clone)]
pub struct Deps {
    pub config: Arc<Config>,
    pub psql: DatabaseConnection,
    pub clock: Arc<dyn Clock>,
    pub token_verifier: Arc<dyn TokenVerifier>,
}
