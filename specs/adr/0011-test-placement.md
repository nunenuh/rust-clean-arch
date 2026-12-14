# ADR 0011 Unit tests in a tests/ folder per unit, integration tests in root

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
The Rust Book teaches inline `mod tests { }`. tokio keeps unit tests in `tests/` folders inside `src`
(`src/sync/tests/`, `src/runtime/tests/`), wired with `#[cfg(test)] mod tests;`.

## Decision
- Every unit (module, submodule, root folder) has a `tests/` folder for its unit tests.
- No inline `mod tests { }` and no `tests.rs` files.
- Integration tests live in the repo-root `tests/`, through `lib.rs`.

## Consequences
- Source files hold no test code.
- Stricter than tokio, which also allows inline tests and `tests.rs` for small files.
