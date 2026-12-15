use axum::Router;
use axum::extract::FromRef;
use axum::routing::post;
use utoipa::OpenApi;

use super::AuthState;

mod errors;
mod handler;
pub mod schemas;

/// All public (no access token needed); `http/router.rs` puts the rate limit on it.
pub fn router<S>() -> Router<S>
where
    AuthState: FromRef<S>,
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/login", post(handler::login))
        .route("/refresh", post(handler::refresh))
        .route("/logout", post(handler::logout))
}

#[derive(OpenApi)]
#[openapi(
    paths(handler::login, handler::refresh, handler::logout),
    components(schemas(schemas::LoginReq, schemas::RefreshReq, schemas::SessionResp)),
    tags((name = "auth"))
)]
pub struct ApiDoc;
