use std::sync::Arc;

use axum::Router;
use axum::extract::FromRef;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use super::UserState;
use crate::shared::domain::TokenVerifier;

mod errors;
mod handlers;
pub mod schemas;

/// Routes anyone may call. Separate so `http/router.rs` can rate-limit them.
pub fn public_router<S>() -> Router<S>
where
    UserState: FromRef<S>,
    S: Clone + Send + Sync + 'static,
{
    Router::new().route("/register", post(handlers::public::register))
}

/// Routes that need an access token.
pub fn router<S>() -> Router<S>
where
    UserState: FromRef<S>,
    Arc<dyn TokenVerifier>: FromRef<S>,
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/me", get(handlers::me::get_me))
        .route("/", get(handlers::admin::list))
        .route("/{id}/role", patch(handlers::admin::change_role))
}

#[derive(OpenApi)]
#[openapi(
    paths(handlers::public::register, handlers::me::get_me, handlers::admin::list, handlers::admin::change_role),
    components(schemas(schemas::RegisterReq, schemas::ChangeRoleReq, schemas::RoleName, schemas::UserResp)),
    tags((name = "users"))
)]
pub struct ApiDoc;
