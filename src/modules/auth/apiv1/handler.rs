use axum::extract::State;

use super::schemas::{LoginReq, RefreshReq, SessionResp};
use crate::http::extractors::{PublicCtx, ValidatedJson};
use crate::http::{ApiError, Envelope};
use crate::modules::auth::AuthState;
use crate::modules::auth::usecases::RefreshInput;

#[utoipa::path(post, path = "/api/v1/auth/login", tag = "auth", request_body = LoginReq,
    responses((status = 200, description = "logged in"), (status = 401, description = "wrong email or password"),
        (status = 429, description = "rate limited")))]
pub async fn login(
    State(state): State<AuthState>,
    PublicCtx(ctx): PublicCtx,
    ValidatedJson(req): ValidatedJson<LoginReq>,
) -> Result<Envelope<SessionResp>, ApiError> {
    let session = state.login.execute(&ctx, req.into()).await?;
    Ok(Envelope::ok(session.into()))
}

#[utoipa::path(post, path = "/api/v1/auth/refresh", tag = "auth", request_body = RefreshReq,
    responses((status = 200, description = "new tokens; the old refresh token is spent"),
        (status = 401, description = "invalid, expired or reused refresh token"), (status = 429, description = "rate limited")))]
pub async fn refresh(
    State(state): State<AuthState>,
    PublicCtx(ctx): PublicCtx,
    ValidatedJson(req): ValidatedJson<RefreshReq>,
) -> Result<Envelope<SessionResp>, ApiError> {
    let session = state.refresh.execute(&ctx, RefreshInput { refresh_token: req.refresh_token }).await?;
    Ok(Envelope::ok(session.into()))
}

#[utoipa::path(post, path = "/api/v1/auth/logout", tag = "auth", request_body = RefreshReq,
    responses((status = 200, description = "session ended"), (status = 429, description = "rate limited")))]
pub async fn logout(
    State(state): State<AuthState>,
    PublicCtx(ctx): PublicCtx,
    ValidatedJson(req): ValidatedJson<RefreshReq>,
) -> Result<Envelope<()>, ApiError> {
    state.logout.execute(&ctx, &req.refresh_token).await?;
    Ok(Envelope::done("logged out"))
}
