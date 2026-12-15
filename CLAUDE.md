# CLAUDE.md

This repo is a guide for writing Rust backends (axum) in a custom Clean Architecture.

Before writing or changing code:
1. Read `specs/README.md`, then `specs/glossary.md`.
2. Read `specs/architecture/` before creating or changing a module.
3. Pick the module's tier from `specs/architecture/tiers.md`. Start at the lowest tier that fits.
4. If a change breaks an Accepted ADR in `specs/adr/`, write a new ADR first. Never change the rule silently.
5. Spec changes go in the same commit as the code they describe.

## Reference code

Copy the shape of the reference module for the tier you build:
- Basic: `src/modules/health/`
- Standard: `src/modules/project/`, `src/modules/todo/`
- Rich: `src/modules/user/`

`specs/README.md` lists what is not proven in code yet.

## Commands

cargo lives in `~/.cargo/bin`. Tasks are in the `Makefile` (`make help`).

- `make db-up`: Postgres on 127.0.0.1:55488
- `make test-db`: all tests, including Postgres
- `make lint`: fmt, clippy `-D warnings`, `scripts/check-layers.sh`
- `make up`: run the app in Docker (`specs/guides/deploy.md`)

Done means `make lint` and `make test-db` both pass. If you change `Dockerfile`, also run `make docker-build`.
