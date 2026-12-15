# Testing

Follows tokio's layout: unit tests live in a `tests/` folder inside `src`, integration tests in the repo-root `tests/`.

| Level | Where | Tests |
|---|---|---|
| **Unit** | `tests/` folder inside each **unit** | domain, usecases with fakes, services, repository contract on the in-memory backend, root code (config, http, dbase) |
| **Integration** | repo-root `tests/` | full HTTP flows through the real app and Postgres |

A **unit** is any folder that owns tests: each module, each submodule of a Bounded module, and each root folder (`platform`, `http`, `dbase`, `shared`, `worker`, ...). Code directly in `src/` (`main.rs`, `lib.rs`, `startup.rs`) is tested in `src/tests/`.

## Rules

1. Every unit has a `tests/` **folder**. Not a `tests.rs` file.
2. No `mod tests { }` inside source files. Source files hold no test code.
3. Inside `tests/`, mirror the source paths.
4. Wire it in the unit's `mod.rs`, the same way tokio does:

```rust
/// Unit tests
#[cfg(test)]
mod tests;
```

`#[cfg(test)]` keeps tests out of the release binary. Being inside the unit, tests can reach private items.

## Example

```
modules/user/
├── mod.rs                      # /// Unit tests  #[cfg(test)] mod tests;
└── tests/
    ├── mod.rs                  # mod fakes; mod domain; mod usecases; mod repositories;
    ├── fakes.rs                # FakeMailer, FixedClock, FakeHasher
    ├── domain/
    │   ├── mod.rs
    │   └── email_test.rs
    ├── usecases/
    │   ├── mod.rs
    │   └── register_test.rs
    └── repositories/
        ├── mod.rs
        ├── user_memory.rs      # MemoryUserRepository (tests only, ADR 0017)
        └── user_contract.rs    # contract suite on the memory backend
```

## Fakes used by several units

Put them in `shared/tests/fakes.rs` as `pub(crate)`. Other units' tests import them from there.

## Contract tests

One test suite per repository trait, written once, run against every backend, all inside the unit's `tests/repositories/`:
- the in-memory backend: always
- Postgres: only when `TEST_PSQL_URL` is set (`make test-db`). Each test gets a fresh, migrated database (`dbase/tests/test_db.rs`). It is dropped by `drop_db()`, or on `Drop` if the test panics first.

Repo-root `tests/` can't run it: it is a separate crate and can't see `#[cfg(test)]` code.

Tests that need Postgres print `skipped: set TEST_PSQL_URL ...` instead of failing when it is not set.

## Integration tests

Repo-root `tests/` only sees the public API, so `src/lib.rs` exports `build_app(config)`. `main.rs` only calls it.

## In-memory repositories

Tests only. They live in the unit's `tests/repositories/` (ADR 0017 In-memory repositories are for tests only).
