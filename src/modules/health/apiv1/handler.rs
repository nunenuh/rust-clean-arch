use axum::extract::State;
use axum::http::StatusCode;

use super::schemas::HealthResp;
use crate::http::Envelope;
use crate::http::extractors::PublicCtx;
use crate::modules::health::HealthState;

#[utoipa::path(get, path = "/health", tag = "health",
    responses((status = 200, description = "all up"), (status = 503, description = "something is down")))]
pub async fn check(State(state): State<HealthState>, PublicCtx(ctx): PublicCtx) -> Envelope<HealthResp> {
    let report = state.check.execute(&ctx).await;
    let (status, message) =
        if report.is_healthy() { (StatusCode::OK, "healthy") } else { (StatusCode::SERVICE_UNAVAILABLE, "unhealthy") };
    Envelope::with(status, message, report.into())
}
