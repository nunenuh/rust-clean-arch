use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ActiveValue::NotSet, ColumnTrait, DatabaseConnection, DbErr, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect, Set, SqlErr,
};
use uuid::Uuid;

use super::domain::{Project, ProjectError, ProjectId, ProjectName, ProjectRepository};
use crate::dbase::psql::models::project;
use crate::shared::domain::{Page, PageRequest};

pub struct PsqlProjectRepository {
    db: DatabaseConnection,
}

impl PsqlProjectRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl ProjectRepository for PsqlProjectRepository {
    async fn insert(&self, p: &Project) -> Result<(), ProjectError> {
        to_active(p).insert(&self.db).await.map_err(|e| match e.sql_err() {
            Some(SqlErr::UniqueConstraintViolation(_)) => ProjectError::AlreadyExists,
            _ => db_err(e),
        })?;
        Ok(())
    }

    async fn get(&self, id: ProjectId) -> Result<Option<Project>, ProjectError> {
        let row = project::Entity::find_by_id(id.0).one(&self.db).await.map_err(db_err)?;
        row.map(from_row).transpose()
    }

    async fn update(&self, p: &Project) -> Result<Project, ProjectError> {
        // Write only if nobody changed the row since it was read (optimistic lock).
        let saved = Project { version: p.version + 1, ..p.clone() };
        let mut changes = to_active(&saved);
        changes.id = NotSet;
        changes.owner_id = NotSet;
        changes.created_at = NotSet;
        let result = project::Entity::update_many()
            .set(changes)
            .filter(project::Column::Id.eq(p.id.0))
            .filter(project::Column::Version.eq(p.version))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        if result.rows_affected == 1 {
            return Ok(saved);
        }
        let exists = project::Entity::find_by_id(p.id.0).count(&self.db).await.map_err(db_err)? > 0;
        Err(if exists { ProjectError::Conflict } else { ProjectError::NotFound })
    }

    async fn delete(&self, id: ProjectId) -> Result<(), ProjectError> {
        project::Entity::delete_by_id(id.0).exec(&self.db).await.map_err(db_err)?;
        Ok(())
    }

    async fn list_by_owner(&self, owner_id: Uuid, page: PageRequest) -> Result<Page<Project>, ProjectError> {
        let query = project::Entity::find().filter(project::Column::OwnerId.eq(owner_id));
        let total = query.clone().count(&self.db).await.map_err(db_err)?;
        let rows = query
            .order_by_desc(project::Column::CreatedAt)
            .order_by_desc(project::Column::Id)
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
fn from_row(m: project::Model) -> Result<Project, ProjectError> {
    let name = ProjectName::parse(&m.name).map_err(|_| {
        tracing::error!(project_id = %m.id, "stored project has an invalid name");
        ProjectError::Unavailable
    })?;
    Ok(Project {
        id: ProjectId(m.id),
        owner_id: m.owner_id,
        name,
        description: m.description,
        created_at: m.created_at,
        updated_at: m.updated_at,
        version: m.version,
    })
}

fn to_active(p: &Project) -> project::ActiveModel {
    project::ActiveModel {
        id: Set(p.id.0),
        owner_id: Set(p.owner_id),
        name: Set(p.name.as_str().to_owned()),
        description: Set(p.description.clone()),
        created_at: Set(p.created_at),
        updated_at: Set(p.updated_at),
        version: Set(p.version),
    }
}

fn db_err(e: DbErr) -> ProjectError {
    tracing::error!(error = %e, "project repository");
    ProjectError::Unavailable
}
