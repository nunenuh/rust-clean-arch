use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::Validate;

use crate::http::serde::double_option;
use crate::modules::todo::domain::Todo;
use crate::modules::todo::usecases::CreateTodoInput;
use crate::shared::domain::PageRequest;

#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateTodoReq {
    pub project_id: Uuid,
    #[validate(length(min = 1, max = 200))]
    pub title: String,
    #[validate(length(max = 2000))]
    pub description: Option<String>,
}

impl From<CreateTodoReq> for CreateTodoInput {
    fn from(r: CreateTodoReq) -> Self {
        Self { project_id: r.project_id, title: r.title, description: r.description }
    }
}

/// Omitted fields stay unchanged. `"description": null` clears it.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateTodoReq {
    #[validate(length(min = 1, max = 200))]
    pub title: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>)]
    #[validate(length(max = 2000))]
    pub description: Option<Option<String>>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ListTodosQuery {
    pub project_id: Uuid,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

impl ListTodosQuery {
    pub fn page(&self) -> PageRequest {
        PageRequest::new(self.page, self.page_size)
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TodoResp {
    pub id: Uuid,
    pub project_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub done: bool,
    pub started_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Todo> for TodoResp {
    fn from(t: Todo) -> Self {
        Self {
            id: t.id.0,
            project_id: t.project_id,
            title: t.title.as_str().to_owned(),
            description: t.description,
            done: t.done,
            started_at: t.started_at,
            ended_at: t.ended_at,
            created_at: t.created_at,
            updated_at: t.updated_at,
        }
    }
}
