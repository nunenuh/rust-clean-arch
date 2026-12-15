use axum::extract::State;

use crate::http::extractors::{PublicCtx, ValidatedJson};
use crate::http::{ApiError, Envelope};
use crate::modules::user::UserState;
use crate::modules::user::apiv1::schemas::{RegisterReq, UserResp};

#[utoipa::path(post, path = "/api/v1/users/register", tag = "users", request_body = RegisterReq,
    responses((status = 201, description = "registered"), (status = 409, description = "email taken"),
        (status = 422, description = "invalid input")))]
pub async fn register(
    State(state): State<UserState>,
    PublicCtx(ctx): PublicCtx,
    ValidatedJson(req): ValidatedJson<RegisterReq>,
) -> Result<Envelope<UserResp>, ApiError> {
    let user = state.register.execute(&ctx, req.into()).await?;
    Ok(Envelope::created(user.into()))
}
