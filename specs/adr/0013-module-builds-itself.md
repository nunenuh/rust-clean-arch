# ADR 0013 Each module builds itself; startup.rs calls it

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
Something must build repositories → services → usecases once at startup (axum's `AppState`).
In one central file this grows with every module.

## Decision
- Each module has `pub fn build(deps: &Deps) -> <Name>State` in its `mod.rs`.
- `src/startup.rs` holds `AppState` and calls one `build()` per module.
- `serve`, `worker` and CLI commands share the same `AppState`.

## Consequences
- `startup.rs` grows by one line per module.
- A module is complete in its own folder, including how it is assembled.
