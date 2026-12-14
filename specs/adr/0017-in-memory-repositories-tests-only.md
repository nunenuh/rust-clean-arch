# ADR 0017 In-memory repositories are for tests only

- **Status:** Accepted
- **Date:** 2026-12-15

## Decision
In-memory repositories exist only for tests. They live in the unit's `tests/` folder
(`tests/repositories/user_memory.rs`), not in `repositories/`. A demo uses Postgres in Docker.

## Consequences
- Source folders hold only real backends.
- The contract suite still runs on the memory backend in unit tests and on real backends in integration tests.
