use axum::extract::State;
use uuid::Uuid;

use crate::http::extractors::{CurrentUser, Path, Query, ValidatedJson};
use crate::http::{ApiError, Envelope, ListEnvelope};
use crate::modules::user::UserState;
use crate::modules::user::apiv1::schemas::{ChangeRoleReq, PageQuery, UserResp};
use crate::modules::user::domain::UserId;
use crate::modules::user::usecases::admin::ChangeRoleInput;

#[utoipa::path(get, path = "/api/v1/users", tag = "users", params(PageQuery), security(("bearer" = [])),
    responses((status = 200, description = "all users"), (status = 401, description = "no token"),
        (status = 403, description = "not an admin")))]
pub async fn list(
    State(state): State<UserState>,
    CurrentUser(ctx): CurrentUser,
    Query(q): Query<PageQuery>,
) -> Result<ListEnvelope<UserResp>, ApiError> {
    let page = state.list.execute(&ctx, q.into()).await?;
    Ok(ListEnvelope::from_page(page, UserResp::from))
}

#[utoipa::path(patch, path = "/api/v1/users/{id}/role", tag = "users", request_body = ChangeRoleReq,
    security(("bearer" = [])),
    responses((status = 200, description = "role changed"), (status = 401, description = "no token"),
        (status = 403, description = "not an admin"), (status = 404, description = "no such user"),
        (status = 409, description = "own role, or changed by someone else"), (status = 422, description = "unknown role")))]
pub async fn change_role(
    State(state): State<UserState>,
    CurrentUser(ctx): CurrentUser,
    Path(id): Path<Uuid>,
    ValidatedJson(req): ValidatedJson<ChangeRoleReq>,
) -> Result<Envelope<UserResp>, ApiError> {
    let input = ChangeRoleInput { id: UserId(id), role: req.role.into() };
    let user = state.change_role.execute(&ctx, input).await?;
    Ok(Envelope::ok(user.into()))
}
