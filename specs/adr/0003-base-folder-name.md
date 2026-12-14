# ADR 0003 Base folder name

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
A "base" folder was going to hold config, state, security and error mapping.
`core` clashes with Rust's built-in `core` crate and with our own term *core* (domain + usecases).

## Rejected
`core`, `app`, `infra`, `common`, `bootstrap`, `foundation`, `kernel`.

## Decision
No single base folder. Its contents are split by purpose:
- `platform/`: config, telemetry, shutdown (the bottom layer)
- `startup.rs`: builds `AppState` (the top layer)
- `http/`: error mapping, envelope, extractors, middleware
- JWT verify/issue: `shared/services/jwt_hs256.rs` (every module needs verify); password hashing: `modules/auth` or `modules/user` services

## Consequences
- Bottom (`platform`) and top (`startup`) are not mixed in one folder.
- "core" keeps one meaning in the specs.
