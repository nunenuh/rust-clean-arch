use std::sync::Arc;

use axum::Router;
use axum::extract::FromRef;
use axum::routing::{get, post};
use utoipa::OpenApi;

use super::TodoState;
use crate::shared::domain::TokenVerifier;

mod errors;
mod handler;
pub mod schemas;

pub fn router<S>() -> Router<S>
where
    TodoState: FromRef<S>,
    Arc<dyn TokenVerifier>: FromRef<S>,
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/", get(handler::list).post(handler::create))
        .route("/{id}", get(handler::get).patch(handler::update).delete(handler::delete))
        .route("/{id}/done", post(handler::mark_done))
        .route("/{id}/start", post(handler::start))
        .route("/{id}/stop", post(handler::stop))
}

#[derive(OpenApi)]
#[openapi(
    paths(handler::create, handler::list, handler::get, handler::update, handler::delete,
          handler::mark_done, handler::start, handler::stop),
    components(schemas(schemas::CreateTodoReq, schemas::UpdateTodoReq, schemas::TodoResp)),
    tags((name = "todos"))
)]
pub struct ApiDoc;
