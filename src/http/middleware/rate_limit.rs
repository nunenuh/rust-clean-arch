use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::header::RETRY_AFTER;
use axum::http::{Response, StatusCode};
use axum::response::IntoResponse;
use tower_governor::GovernorError;
use tower_governor::GovernorLayer;
use tower_governor::governor::GovernorConfigBuilder;

use crate::http::ApiError;
use crate::platform::config::RateLimitConfig;

/// Limits every route in `router` per client IP (`tower_governor`), answering 429 `RATE_LIMITED`.
///
/// The IP is the TCP peer, so `main.rs` serves with `into_make_service_with_connect_info`.
/// Behind a proxy every client shares the proxy's IP: switch to a forwarded-header key
/// extractor only if the proxy overwrites that header.
pub fn limit<S>(router: Router<S>, config: &RateLimitConfig) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let governor = Arc::new(
        GovernorConfigBuilder::default()
            .per_second(config.refill_seconds.max(1))
            .burst_size(config.burst.max(1))
            .finish()
            .expect("period and burst are at least 1"),
    );
    // Forget idle clients now and then, so the table of IPs can't grow forever.
    let limiter = governor.limiter().clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(60));
        loop {
            tick.tick().await;
            limiter.retain_recent();
        }
    });
    router.layer(GovernorLayer::new(governor).error_handler(to_response))
}

fn to_response(error: GovernorError) -> Response<Body> {
    match error {
        GovernorError::TooManyRequests { wait_time, .. } => {
            let mut res =
                ApiError::new(StatusCode::TOO_MANY_REQUESTS, "RATE_LIMITED", "too many requests; try again later")
                    .into_response();
            res.headers_mut().insert(RETRY_AFTER, wait_time.into());
            res
        }
        GovernorError::UnableToExtractKey => {
            ApiError::internal("rate limit: no client IP (serve with connect info)").into_response()
        }
        GovernorError::Other { code, msg, .. } => {
            ApiError::new(code, "RATE_LIMITED", msg.unwrap_or_else(|| "rate limited".into())).into_response()
        }
    }
}
