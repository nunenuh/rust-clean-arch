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
| Models are generated from the DB (`sea-orm-cli generate entity`), then committed | schema stays the source of truth |
| One folder per database; same short name everywhere (`psql`, `mysql`, `redis`) | `dbase/psql/` ↔ `user_psql.rs` ↔ `migration/src/psql/` |
| Only repositories (and startup) import `dbase` | core never sees rows |
| `dbase` never imports `modules/` | one-way dependency |
| Each database has its own config entry (`PSQL_URL`, `MYSQL_URL`) | startup connects only what is configured |

S3 and file storage are not databases: their repositories set up their own clients from config.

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
