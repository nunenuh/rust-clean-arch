use axum::routing::get;
use axum::{Json, Router};
use tower_http::cors::CorsLayer;

use super::{ApiError, middleware, openapi};
use crate::modules::{health, project, todo, user};
use crate::startup::AppState;

/// The whole HTTP app: every module mounted under `/api/v1`, plus middleware.
pub fn build(state: AppState) -> Router {
    Router::new()
        .nest("/health", health::apiv1::router())
        .nest("/api/v1/projects", project::apiv1::router())
        .nest("/api/v1/todos", todo::apiv1::router())
        .nest("/api/v1/users", user::apiv1::router())
        .route("/openapi.json", get(|| async { Json(openapi::spec()) }))
        .fallback(|| async { ApiError::not_found() })
        .layer(CorsLayer::permissive())
        .layer(middleware::propagate_request_id())
        .layer(middleware::trace())
        .layer(middleware::set_request_id())
        .with_state(state)
}
