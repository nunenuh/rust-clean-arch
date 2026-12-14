use sea_orm_migration::{prelude::*, schema::*};

use super::m20261215_000001_create_projects::Projects;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Todos::Table)
                    .if_not_exists()
                    .col(pk_uuid(Todos::Id))
                    .col(uuid(Todos::ProjectId))
                    .col(string_len(Todos::Title, 200))
                    .col(text_null(Todos::Description))
                    .col(boolean(Todos::Done).default(false))
                    .col(timestamp_with_time_zone_null(Todos::StartedAt))
                    .col(timestamp_with_time_zone_null(Todos::EndedAt))
                    .col(timestamp_with_time_zone(Todos::CreatedAt))
                    .col(timestamp_with_time_zone(Todos::UpdatedAt))
                    .col(integer(Todos::Version).default(1))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_todos_project_id")
                            .from(Todos::Table, Todos::ProjectId)
                            .to(Projects::Table, Projects::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;
        manager
            .create_index(
                Index::create().name("idx_todos_project_id").table(Todos::Table).col(Todos::ProjectId).to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.drop_table(Table::drop().table(Todos::Table).to_owned()).await
    }
}

#[derive(DeriveIden)]
enum Todos {
    Table,
    Id,
    ProjectId,
    Title,
    Description,
    Done,
    StartedAt,
    EndedAt,
    CreatedAt,
    UpdatedAt,
    Version,
}
