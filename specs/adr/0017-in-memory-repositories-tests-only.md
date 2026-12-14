# ADR 0017 In-memory repositories are for tests only

- **Status:** Accepted
- **Date:** 2026-12-15

## Decision
In-memory repositories exist only for tests. They live in the unit's `tests/` folder
(`tests/repositories/user_memory.rs`), not in `repositories/`. A demo uses Postgres in Docker.

## Consequences
- Source folders hold only real backends.
- The contract suite runs on the memory backend and on Postgres, both inside the unit's `tests/` (Postgres only with `TEST_PSQL_URL`). Repo-root `tests/` is a separate crate and can't see `#[cfg(test)]` code.
