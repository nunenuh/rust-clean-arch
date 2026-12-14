use axum::Router;
use axum::extract::FromRef;
use axum::routing::get;
use utoipa::OpenApi;

use super::HealthState;

mod handler;
mod schemas;

pub fn router<S>() -> Router<S>
where
    HealthState: FromRef<S>,
    S: Clone + Send + Sync + 'static,
{
    Router::new().route("/", get(handler::check))
}

#[derive(OpenApi)]
#[openapi(paths(handler::check), components(schemas(schemas::HealthResp)))]
pub struct ApiDoc;
