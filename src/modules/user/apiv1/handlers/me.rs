use axum::extract::State;

use crate::http::extractors::CurrentUser;
use crate::http::{ApiError, Envelope};
use crate::modules::user::UserState;
use crate::modules::user::apiv1::schemas::UserResp;

#[utoipa::path(get, path = "/api/v1/users/me", tag = "users", security(("bearer" = [])),
    responses((status = 200, description = "the caller's account"), (status = 401, description = "no token")))]
pub async fn get_me(
    State(state): State<UserState>,
    CurrentUser(ctx): CurrentUser,
) -> Result<Envelope<UserResp>, ApiError> {
    let user = state.get_me.execute(&ctx).await?;
    Ok(Envelope::ok(user.into()))
}
