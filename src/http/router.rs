use axum::routing::get;
use axum::{Json, Router};

use super::{ApiError, middleware, openapi};
use crate::modules::{auth, health, project, todo, user};
use crate::platform::config::{HttpConfig, RateLimitConfig};
use crate::startup::AppState;

/// The whole HTTP app: every module mounted under `/api/v1`, plus middleware.
/// Fails on bad settings (CORS origins).
pub fn build(state: AppState, http: &HttpConfig, rate_limit: &RateLimitConfig) -> anyhow::Result<Router> {
    // Public routes that check passwords or create accounts get a per-IP limit.
    let limited =
        Router::new().nest("/api/v1/auth", auth::apiv1::router()).nest("/api/v1/users", user::apiv1::public_router());
    Ok(Router::new()
        .merge(middleware::limit(limited, rate_limit))
        .nest("/health", health::apiv1::router())
        .nest("/api/v1/projects", project::apiv1::router())
        .nest("/api/v1/todos", todo::apiv1::router())
        .nest("/api/v1/users", user::apiv1::router())
        // new-module: route
        .route("/openapi.json", get(|| async { Json(openapi::spec()) }))
        .fallback(|| async { ApiError::not_found() })
        .method_not_allowed_fallback(|| async { ApiError::method_not_allowed() })
        .layer(middleware::cors(&http.cors_origins)?)
        .layer(middleware::propagate_request_id())
        .layer(middleware::trace())
        .layer(middleware::set_request_id())
        .layer(axum::middleware::map_request(middleware::drop_bad_request_id))
        .with_state(state))
}
