use axum::extract::State;
use uuid::Uuid;

use super::schemas::{CreateProjectReq, PageQuery, ProjectResp, UpdateProjectReq};
use crate::http::extractors::{CurrentUser, Path, Query, ValidatedJson};
use crate::http::{ApiError, Envelope, ListEnvelope};
use crate::modules::project::ProjectState;
use crate::modules::project::domain::ProjectId;
use crate::modules::project::usecases::UpdateProjectInput;

#[utoipa::path(post, path = "/api/v1/projects", tag = "projects", request_body = CreateProjectReq,
    security(("bearer" = [])),
    responses((status = 201, description = "created"), (status = 422, description = "invalid input")))]
pub async fn create(
    State(state): State<ProjectState>,
    CurrentUser(ctx): CurrentUser,
    ValidatedJson(req): ValidatedJson<CreateProjectReq>,
) -> Result<Envelope<ProjectResp>, ApiError> {
    let project = state.create.execute(&ctx, req.into()).await?;
    Ok(Envelope::created(project.into()))
}

#[utoipa::path(get, path = "/api/v1/projects", tag = "projects", params(PageQuery),
    security(("bearer" = [])), responses((status = 200, description = "the caller's projects")))]
pub async fn list(
    State(state): State<ProjectState>,
    CurrentUser(ctx): CurrentUser,
    Query(q): Query<PageQuery>,
) -> Result<ListEnvelope<ProjectResp>, ApiError> {
    let page = state.list.execute(&ctx, q.into()).await?;
    Ok(ListEnvelope::from_page(page, ProjectResp::from))
}

#[utoipa::path(get, path = "/api/v1/projects/{id}", tag = "projects", security(("bearer" = [])),
    responses((status = 200, description = "found"), (status = 404, description = "not found")))]
pub async fn get(
    State(state): State<ProjectState>,
    CurrentUser(ctx): CurrentUser,
    Path(id): Path<Uuid>,
) -> Result<Envelope<ProjectResp>, ApiError> {
    let project = state.get.execute(&ctx, ProjectId(id)).await?;
    Ok(Envelope::ok(project.into()))
}

#[utoipa::path(patch, path = "/api/v1/projects/{id}", tag = "projects", request_body = UpdateProjectReq,
    security(("bearer" = [])), responses((status = 200, description = "updated"), (status = 404, description = "not found")))]
pub async fn update(
    State(state): State<ProjectState>,
    CurrentUser(ctx): CurrentUser,
    Path(id): Path<Uuid>,
    ValidatedJson(req): ValidatedJson<UpdateProjectReq>,
) -> Result<Envelope<ProjectResp>, ApiError> {
    let input = UpdateProjectInput { id: ProjectId(id), name: req.name, description: req.description };
    let project = state.update.execute(&ctx, input).await?;
    Ok(Envelope::ok(project.into()))
}

#[utoipa::path(delete, path = "/api/v1/projects/{id}", tag = "projects", security(("bearer" = [])),
    responses((status = 200, description = "deleted"), (status = 404, description = "not found")))]
pub async fn delete(
    State(state): State<ProjectState>,
    CurrentUser(ctx): CurrentUser,
    Path(id): Path<Uuid>,
) -> Result<Envelope<()>, ApiError> {
    state.delete.execute(&ctx, ProjectId(id)).await?;
    Ok(Envelope::done("project deleted"))
}
