# ADR 0004 Stack: axum and SeaORM

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
The team prefers an ORM over hand-written SQL. Rust has two main ORMs:
- **SeaORM**: async, built on sqlx, supports Postgres, MySQL and SQLite with the same code.
- **Diesel**: mature, but its core is sync (async needs the extra `diesel-async` crate).

## Decision
| Need | Crate |
|---|---|
| HTTP | axum |
| Database | **SeaORM** (Postgres; MySQL when needed) |
| Migrations | `sea-orm-migration` (Rust code, in the `migration/` crate) |
| JSON / validation | serde, validator |
| OpenAPI | utoipa |
| Errors | thiserror |
| Async traits behind `Arc<dyn …>` | async-trait |
| Logs | tracing |
| Passwords / tokens | argon2, jsonwebtoken |

## Consequences
- SeaORM calls its table types "entities". In this repo they are **DB models**; "entity" means the domain type. SeaORM models never leave repositories.
- SeaORM's `ConnectionTrait` is implemented by both a connection and a transaction, so one repository works inside or outside a transaction (helps ADR 0008 Transactions).
- The `migration/` crate makes the repo a small Cargo workspace (`.` + `migration`) from day one.
