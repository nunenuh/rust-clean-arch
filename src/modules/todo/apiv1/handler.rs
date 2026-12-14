use axum::extract::State;
use uuid::Uuid;

use super::schemas::{CreateTodoReq, ListTodosQuery, TodoResp, UpdateTodoReq};
use crate::http::extractors::{CurrentUser, Path, Query, ValidatedJson};
use crate::http::{ApiError, Envelope, ListEnvelope};
use crate::modules::todo::TodoState;
use crate::modules::todo::domain::TodoId;
use crate::modules::todo::usecases::UpdateTodoInput;

#[utoipa::path(post, path = "/api/v1/todos", tag = "todos", request_body = CreateTodoReq, security(("bearer" = [])),
    responses((status = 201, description = "created"), (status = 404, description = "project not found")))]
pub async fn create(
    State(state): State<TodoState>,
    CurrentUser(ctx): CurrentUser,
    ValidatedJson(req): ValidatedJson<CreateTodoReq>,
) -> Result<Envelope<TodoResp>, ApiError> {
    let todo = state.create.execute(&ctx, req.into()).await?;
    Ok(Envelope::created(todo.into()))
}

#[utoipa::path(get, path = "/api/v1/todos", tag = "todos", params(ListTodosQuery), security(("bearer" = [])),
    responses((status = 200, description = "todos of a project")))]
pub async fn list(
    State(state): State<TodoState>,
    CurrentUser(ctx): CurrentUser,
    Query(q): Query<ListTodosQuery>,
) -> Result<ListEnvelope<TodoResp>, ApiError> {
    let page = state.list.execute(&ctx, q.project_id, q.page()).await?;
    Ok(ListEnvelope::from_page(page, TodoResp::from))
}

#[utoipa::path(get, path = "/api/v1/todos/{id}", tag = "todos", security(("bearer" = [])),
    responses((status = 200, description = "found"), (status = 404, description = "not found")))]
pub async fn get(
    State(state): State<TodoState>,
    CurrentUser(ctx): CurrentUser,
    Path(id): Path<Uuid>,
) -> Result<Envelope<TodoResp>, ApiError> {
    let todo = state.get.execute(&ctx, TodoId(id)).await?;
    Ok(Envelope::ok(todo.into()))
}

#[utoipa::path(patch, path = "/api/v1/todos/{id}", tag = "todos", request_body = UpdateTodoReq, security(("bearer" = [])),
    responses((status = 200, description = "updated"), (status = 404, description = "not found")))]
pub async fn update(
    State(state): State<TodoState>,
    CurrentUser(ctx): CurrentUser,
    Path(id): Path<Uuid>,
    ValidatedJson(req): ValidatedJson<UpdateTodoReq>,
) -> Result<Envelope<TodoResp>, ApiError> {
    let input = UpdateTodoInput { id: TodoId(id), title: req.title, description: req.description };
    let todo = state.update.execute(&ctx, input).await?;
    Ok(Envelope::ok(todo.into()))
}

#[utoipa::path(delete, path = "/api/v1/todos/{id}", tag = "todos", security(("bearer" = [])),
    responses((status = 200, description = "deleted"), (status = 404, description = "not found")))]
pub async fn delete(
    State(state): State<TodoState>,
    CurrentUser(ctx): CurrentUser,
    Path(id): Path<Uuid>,
) -> Result<Envelope<()>, ApiError> {
    state.delete.execute(&ctx, TodoId(id)).await?;
    Ok(Envelope::done("todo deleted"))
}

#[utoipa::path(post, path = "/api/v1/todos/{id}/done", tag = "todos", security(("bearer" = [])),
    responses((status = 200, description = "marked done"), (status = 409, description = "already done")))]
pub async fn mark_done(
    State(state): State<TodoState>,
    CurrentUser(ctx): CurrentUser,
    Path(id): Path<Uuid>,
) -> Result<Envelope<TodoResp>, ApiError> {
    let todo = state.mark_done.execute(&ctx, TodoId(id)).await?;
    Ok(Envelope::ok(todo.into()))
}

#[utoipa::path(post, path = "/api/v1/todos/{id}/start", tag = "todos", security(("bearer" = [])),
    responses((status = 200, description = "timer started"), (status = 409, description = "done or already started")))]
pub async fn start(
    State(state): State<TodoState>,
    CurrentUser(ctx): CurrentUser,
    Path(id): Path<Uuid>,
) -> Result<Envelope<TodoResp>, ApiError> {
    let todo = state.start.execute(&ctx, TodoId(id)).await?;
    Ok(Envelope::ok(todo.into()))
}

#[utoipa::path(post, path = "/api/v1/todos/{id}/stop", tag = "todos", security(("bearer" = [])),
    responses((status = 200, description = "timer stopped"), (status = 409, description = "not running")))]
pub async fn stop(
    State(state): State<TodoState>,
    CurrentUser(ctx): CurrentUser,
    Path(id): Path<Uuid>,
) -> Result<Envelope<TodoResp>, ApiError> {
    let todo = state.stop.execute(&ctx, TodoId(id)).await?;
    Ok(Envelope::ok(todo.into()))
}
