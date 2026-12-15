use sea_orm_migration::prelude::*;

mod m20261215_000001_create_projects;
mod m20261215_000002_create_todos;
mod m20261215_000003_create_users;
mod m20261215_000004_create_refresh_tokens;
mod m20261215_000005_create_jobs;
// new-module: migration-mod

/// Migrations for the Postgres database (`PSQL_URL`).
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261215_000001_create_projects::Migration),
            Box::new(m20261215_000002_create_todos::Migration),
            Box::new(m20261215_000003_create_users::Migration),
            Box::new(m20261215_000004_create_refresh_tokens::Migration),
            Box::new(m20261215_000005_create_jobs::Migration),
            // new-module: migration-list
        ]
    }
}
