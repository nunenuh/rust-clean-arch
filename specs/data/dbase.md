# dbase

Connections and DB models (SeaORM), one folder per database.

```
src/dbase/
├── mod.rs                 # pub mod psql; pub mod mysql; pub mod redis;
├── psql/
│   ├── mod.rs             # connect(url) -> DatabaseConnection
│   └── models/            # SeaORM entities, one file per table
│       ├── mod.rs
│       ├── prelude.rs     # re-exports: User, Todo, ...
│       ├── user.rs        # Model, ActiveModel, Entity, Relation
│       └── todo.rs
├── mysql/
│   ├── mod.rs
│   └── models/
├── redis/
│   └── mod.rs             # connect(url) -> connection manager (no models)
└── tests/

migration/                 # repo root: SeaORM migration crate
├── Cargo.toml
└── src/
    ├── lib.rs             # Migrator per database
    ├── psql/
    │   └── m20261215_000001_create_users.rs
    └── mysql/
```

## Naming

SeaORM calls its table types "entities". In this repo:

| SeaORM type | We call it | Lives in |
|---|---|---|
| `user::Model` | DB model | `dbase/psql/models/user.rs` |
| `user::ActiveModel` | DB model for insert/update | same file |
| `User` (domain struct) | entity | `modules/user/domain` |

## Rules

| Rule | Why |
|---|---|
| SeaORM models never leave repositories | the domain must not depend on SeaORM |
| Repositories convert `user::Model ↔ User` | whoever is further out converts |
| Models hold no business logic | rules live in the domain |
| Models are generated with `sea-orm-cli generate entity` when available, or written by hand in exactly that style | schema stays the source of truth |
| One folder per database; same short name everywhere (`psql`, `mysql`, `redis`) | `dbase/psql/` ↔ `user_psql.rs` ↔ `migration/src/psql/` |
| Only repositories (and startup) import `dbase` | core never sees rows |
| `dbase` never imports `modules/` | one-way dependency |
| `from_row` returns `Result`: a stored row that breaks a domain rule is logged and becomes `Unavailable`, never patched with a placeholder | a placeholder would be saved back later |
| Tables a user edits have `version integer not null default 1`; see "Concurrent edits" below | no lost updates |
| Map database constraint errors to domain errors (`e.sql_err()`: foreign key → `ProjectNotFound`, unique → `EmailTaken`) | races between check and write are not 500s |
| Each database has its own config entry (`PSQL_URL`, `MYSQL_URL`) | startup connects only what is configured |

S3 and file storage are not databases: their repositories set up their own clients from config.

## Concurrent edits (optimistic lock)

Two requests that read the same row and both save would silently overwrite each other
(two `start`s on one todo would both win). So every editable entity carries `version`:

- The entity holds the version it was **read** at (1 on create). Domain methods never touch it.
- `update(&entity) -> Result<Entity, Error>` writes `version = version + 1 WHERE id = ? AND version = ?`
  and returns the saved entity with the new version. The usecase returns that.
- Zero rows changed: the row is missing (`NotFound`) or someone saved first (`Conflict`, HTTP 409 `<MODULE>_CONFLICT`).
- The in-memory test repository does the same; the contract test has a stale-write case.

Reference: `modules/todo/repositories.rs`.

## Repositories with SeaORM

Take `&impl ConnectionTrait` internally, so the same code runs on a connection or inside a transaction:

```rust
// modules/user/repositories/user_psql.rs
impl UserRepository for PsqlUserRepository {
    async fn get(&self, id: UserId) -> Result<Option<User>, UserError> {
        let row = models::user::Entity::find_by_id(id.0).one(&self.db).await.map_err(map_db_err)?;
        Ok(row.map(User::from))
    }
}
```
