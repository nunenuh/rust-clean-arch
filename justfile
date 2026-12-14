# Tasks for rust-clean-arch. Install `just`: cargo install just

test_psql_url := "postgres://app:app@127.0.0.1:55488/postgres"

# Start local Postgres
db-up:
    docker compose -p rust-clean-arch up -d --wait

# Stop local Postgres
db-down:
    docker compose -p rust-clean-arch down

run:
    cargo run -- serve

migrate:
    cargo run -- migrate

# Unit + integration tests without Postgres (Postgres tests skip)
test:
    cargo test --workspace

# All tests, including Postgres ones (needs `just db-up`)
test-db:
    TEST_PSQL_URL={{test_psql_url}} cargo test --workspace

lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    ./scripts/check-layers.sh

fmt:
    cargo fmt --all
