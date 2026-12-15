# Tooling

## Makefile

`make` is on every machine, so tasks live in a `Makefile` (`make help` lists them).

| Command | Does |
|---|---|
| `make db-up` / `make db-down` | local Postgres on `127.0.0.1:55488` (docker compose) |
| `make migrate` | apply migrations from source (`app migrate`) |
| `make run` | HTTP server from source (`app serve`) |
| `make test` | all tests; Postgres tests skip |
| `make test-db` | all tests including Postgres (`TEST_PSQL_URL`) |
| `make lint` | fmt check, clippy `-D warnings`, layer check |
| `make new-module NAME=note [PLURAL=notes]` | new Standard module, wired in (below) |
| `make test-new-module` | generate modules in a temp copy, then lint + test there (CI runs it) |
| `make docker-build` | build the production image |
| `make up` / `make down` | Postgres + migrate + app in Docker (`guides/deploy.md`) |

## Layer check

`scripts/check-layers.sh` fails when:
1. domain/usecases import axum, sea-orm, tower, `http` or `dbase`
2. `shared` imports `modules`, `http` or `startup`
3. `platform` imports any other part of the app
4. a module uses another module's `repositories`, `services` or `apiv1`
5. a source file has an inline `mod tests { }`
6. `apiv1` uses its module's `repositories`, `services`, `dbase` or `sea_orm`
7. `repositories` / `services` use their own module's `usecases`, or axum / `http`

Run by `make lint` and CI. When the app becomes a workspace, crate dependencies enforce this instead.

## Module templates

`make new-module NAME=note` (`scripts/new-module.sh`) renders `templates/module/` into a working
Standard module: a user-owned resource with a title and description, CRUD usecases, Postgres
repository, `apiv1`, unit tests, a contract test, an HTTP test, DB model and migration.

| Placeholder | `NAME=line_item` gives |
|---|---|
| `__name__` | `line_item` (folder, file, field names) |
| `__Name__` | `LineItem` (types) |
| `__names__` / `__Names__` | `line_items` / `LineItems` (table, migration) |
| `__NAME__` | `LINE_ITEM` (error codes) |
| `__url__` | `line-items` (`/api/v1/line-items`) |

It wires the module in by adding one line above each `// new-module: <where>` marker comment
(`modules/mod.rs`, `startup.rs`, `http/router.rs`, `http/openapi.rs`, `dbase/psql/models/mod.rs`,
`migration/src/psql/mod.rs`). Keep those comments. Basic and Rich modules: copy the reference module.

The template is a copy of `src/modules/project/`. When that module's shape changes, change the
template too; `make test-new-module` (in CI) fails if the template no longer builds or passes its tests.

## Project files

| File | Holds |
|---|---|
| `Makefile` | tasks (above) |
| `Dockerfile`, `.dockerignore` | production image (`guides/deploy.md`) |
| `docker-compose.yml` | Postgres for dev/tests; `app` profile runs the image |
| `.env.example` | every config key, no real secrets |
| `rustfmt.toml`, `clippy.toml` | style and lints |
| `Cargo.toml` | edition 2024, `rust-version` set, workspace `.` + `migration` |
| `.github/workflows/ci.yml` | `make lint` + `make test-db` + `make test-new-module` with a Postgres service, and a Docker build |
| `templates/module/` | the `make new-module` template (`*.tmpl`, not compiled) |
