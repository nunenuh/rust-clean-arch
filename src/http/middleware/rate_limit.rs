use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::header::RETRY_AFTER;
use axum::http::{Request, Response, StatusCode};
use axum::response::IntoResponse;
use tower_governor::GovernorError;
use tower_governor::GovernorLayer;
use tower_governor::governor::GovernorConfigBuilder;
use tower_governor::key_extractor::KeyExtractor;

use crate::http::ApiError;
use crate::platform::config::RateLimitConfig;

/// Limits every route in `router` per client network (`tower_governor`), answering 429 `RATE_LIMITED`.
///
/// The client is the TCP peer, so `main.rs` serves with `into_make_service_with_connect_info`.
/// Behind a proxy every client shares the proxy's IP: see `specs/guides/deploy.md`.
pub fn limit<S>(router: Router<S>, config: &RateLimitConfig) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let governor = Arc::new(
        GovernorConfigBuilder::default()
            .key_extractor(ClientNetwork)
            .per_second(config.refill_seconds.max(1))
            .burst_size(config.burst.max(1))
            .finish()
            .expect("period and burst are at least 1"),
    );
    // Forget idle clients now and then, so the table can't grow forever. Holds only a weak
    // reference: the task ends once the app (and its limiter) is dropped.
    let limiter = Arc::downgrade(governor.limiter());
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(60));
        loop {
            tick.tick().await;
            let Some(limiter) = limiter.upgrade() else { return };
            limiter.retain_recent();
        }
    });
    router.layer(GovernorLayer::new(governor).error_handler(to_response))
}

/// The client's IPv4 address, or its IPv6 /64 network: one IPv6 host usually owns a whole /64,
/// so keying on the full address would hand it 2^64 separate limits.
#[derive(Debug, Clone, Copy)]
pub struct ClientNetwork;

impl KeyExtractor for ClientNetwork {
    type Key = IpAddr;

    fn extract<T>(&self, req: &Request<T>) -> Result<Self::Key, GovernorError> {
        let ConnectInfo(addr) =
            req.extensions().get::<ConnectInfo<SocketAddr>>().ok_or(GovernorError::UnableToExtractKey)?;
        Ok(network_of(addr.ip()))
    }
}

/// IPv4 as is; IPv6 cut to its /64 (IPv4-mapped IPv6 counts as IPv4).
pub fn network_of(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V4(v4) => IpAddr::V4(v4),
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => IpAddr::V4(v4),
            None => IpAddr::V6(Ipv6Addr::from(u128::from(v6) & !((1u128 << 64) - 1))),
        },
    }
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
        // Logged in full; the client sees only "internal error".
        other => ApiError::internal(format!("rate limit: {other}")).into_response(),
    }
}
