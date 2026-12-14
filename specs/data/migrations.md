# Migrations

- Tool: `sea-orm-migration`. Migrations are Rust files in the root `migration/` crate.
- One folder and one `Migrator` per database: `migration/src/psql/`, `migration/src/mysql/`.
- File name: `mYYYYMMDD_HHMMSS_<what>.rs` (SeaORM's default).
- Run with `app migrate` (calls the migrator) or `sea-orm-cli migrate up`.
- After a migration, update DB models: `sea-orm-cli generate entity -o src/dbase/psql/models`, or by hand in the same style.
- Never edit a migration that has run anywhere shared. Add a new one.
