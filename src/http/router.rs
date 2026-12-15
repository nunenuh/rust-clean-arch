use axum::routing::get;
use axum::{Json, Router};
use tower_http::cors::CorsLayer;

use super::{ApiError, middleware, openapi};
use crate::modules::{auth, health, project, todo, user};
use crate::platform::config::RateLimitConfig;
use crate::startup::AppState;

/// The whole HTTP app: every module mounted under `/api/v1`, plus middleware.
pub fn build(state: AppState, rate_limit: &RateLimitConfig) -> Router {
    // Public routes that check passwords or create accounts get a per-IP limit.
    let limited =
        Router::new().nest("/api/v1/auth", auth::apiv1::router()).nest("/api/v1/users", user::apiv1::public_router());
    Router::new()
        .merge(middleware::limit(limited, rate_limit))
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
