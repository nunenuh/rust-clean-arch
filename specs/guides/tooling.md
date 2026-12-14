# Tooling

## justfile

```make
run:      cargo run -- serve
test:     cargo test
lint:     cargo fmt --check && cargo clippy --all-targets -- -D warnings && ./scripts/check-layers.sh
migrate:  cargo run -- migrate
new-module name tier:  ./scripts/new-module.sh {{name}} {{tier}}
```

## Layer check

```bash
# scripts/check-layers.sh
! grep -rnE 'use (axum|sea_orm)' src/modules/*/domain* src/modules/*/usecases* src/shared/domain \
  || { echo "core must not import axum or sea-orm"; exit 1; }
```

Run by `just lint` and CI. When the app becomes a workspace, crate dependencies enforce this instead.

## Module templates

`templates/basic/`, `templates/standard/`, `templates/rich/` hold a module skeleton per tier.
`just new-module invoice standard` copies one into `src/modules/invoice/` and renames it.

## Project files

| File | Holds |
|---|---|
| `docker-compose.yml` | Postgres, Redis |
| `.env.example` | every config key, no real secrets |
| `rustfmt.toml`, `clippy.toml` | style and lints |
| `Cargo.toml` | edition 2024, `rust-version` set, workspace `.` + `migration` |
| `.github/workflows/ci.yml` | `just lint` + `just test` with a Postgres service |
