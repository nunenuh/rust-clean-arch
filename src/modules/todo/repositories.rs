use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ActiveValue::NotSet, ColumnTrait, DatabaseConnection, DbErr, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect, Set, SqlErr,
};
use uuid::Uuid;

use super::domain::{Todo, TodoError, TodoId, TodoRepository, TodoTitle};
use crate::dbase::psql::models::todo;
use crate::shared::domain::{Page, PageRequest};

pub struct PsqlTodoRepository {
    db: DatabaseConnection,
}

impl PsqlTodoRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl TodoRepository for PsqlTodoRepository {
    async fn insert(&self, t: &Todo) -> Result<(), TodoError> {
        to_active(t).insert(&self.db).await.map_err(|e| match e.sql_err() {
            // The project was deleted between the access check and this insert.
            Some(SqlErr::ForeignKeyConstraintViolation(_)) => TodoError::ProjectNotFound,
            _ => db_err(e),
        })?;
        Ok(())
    }

    async fn get(&self, id: TodoId) -> Result<Option<Todo>, TodoError> {
        let row = todo::Entity::find_by_id(id.0).one(&self.db).await.map_err(db_err)?;
        row.map(from_row).transpose()
    }

    async fn update(&self, t: &Todo) -> Result<Todo, TodoError> {
        // Write only if nobody changed the row since it was read (optimistic lock).
        let saved = Todo { version: t.version + 1, ..t.clone() };
        let mut changes = to_active(&saved);
        changes.id = NotSet;
        changes.project_id = NotSet;
        changes.created_at = NotSet;
        let result = todo::Entity::update_many()
            .set(changes)
            .filter(todo::Column::Id.eq(t.id.0))
            .filter(todo::Column::Version.eq(t.version))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        if result.rows_affected == 1 {
            return Ok(saved);
        }
        let exists = todo::Entity::find_by_id(t.id.0).count(&self.db).await.map_err(db_err)? > 0;
        Err(if exists { TodoError::Conflict } else { TodoError::NotFound })
    }

    async fn delete(&self, id: TodoId) -> Result<(), TodoError> {
        todo::Entity::delete_by_id(id.0).exec(&self.db).await.map_err(db_err)?;
        Ok(())
    }

    async fn list_by_project(&self, project_id: Uuid, page: PageRequest) -> Result<Page<Todo>, TodoError> {
        let query = todo::Entity::find().filter(todo::Column::ProjectId.eq(project_id));
        let total = query.clone().count(&self.db).await.map_err(db_err)?;
        let rows = query
            .order_by_asc(todo::Column::CreatedAt)
            .order_by_asc(todo::Column::Id)
            .offset(page.offset())
            .limit(page.page_size)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        let items = rows.into_iter().map(from_row).collect::<Result<Vec<_>, _>>()?;
        Ok(Page { items, total, request: page })
    }
}

// ---------- conversions: DB model <-> entity (only here) ----------

/// A stored row that breaks a domain rule is a data bug: log it and fail, never patch it up.
fn from_row(m: todo::Model) -> Result<Todo, TodoError> {
    let title = TodoTitle::parse(&m.title).map_err(|_| {
        tracing::error!(todo_id = %m.id, "stored todo has an invalid title");
        TodoError::Unavailable
    })?;
    Ok(Todo {
        id: TodoId(m.id),
        project_id: m.project_id,
        title,
        description: m.description,
        done: m.done,
        started_at: m.started_at,
        ended_at: m.ended_at,
        created_at: m.created_at,
        updated_at: m.updated_at,
        version: m.version,
    })
}

fn to_active(t: &Todo) -> todo::ActiveModel {
    todo::ActiveModel {
        id: Set(t.id.0),
        project_id: Set(t.project_id),
        title: Set(t.title.as_str().to_owned()),
        description: Set(t.description.clone()),
        done: Set(t.done),
        started_at: Set(t.started_at),
        ended_at: Set(t.ended_at),
        created_at: Set(t.created_at),
        updated_at: Set(t.updated_at),
        version: Set(t.version),
    }
}

fn db_err(e: DbErr) -> TodoError {
    tracing::error!(error = %e, "todo repository");
    TodoError::Unavailable
}
