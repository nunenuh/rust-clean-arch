use std::sync::Arc;

use axum::Router;
use axum::extract::FromRef;
use axum::routing::get;
use utoipa::OpenApi;

use super::ProjectState;
use crate::shared::domain::TokenVerifier;

mod errors;
mod handler;
pub mod schemas;

pub fn router<S>() -> Router<S>
where
    ProjectState: FromRef<S>,
    Arc<dyn TokenVerifier>: FromRef<S>,
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/", get(handler::list).post(handler::create))
        .route("/{id}", get(handler::get).patch(handler::update).delete(handler::delete))
}

#[derive(OpenApi)]
#[openapi(
    paths(handler::create, handler::list, handler::get, handler::update, handler::delete),
    components(schemas(schemas::CreateProjectReq, schemas::UpdateProjectReq, schemas::ProjectResp)),
    tags((name = "projects"))
)]
pub struct ApiDoc;
