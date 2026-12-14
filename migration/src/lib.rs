//! Database migrations, one `Migrator` per database (specs/data/migrations.md).

pub mod psql;

pub use sea_orm_migration::MigratorTrait;
