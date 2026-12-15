//! Tests that need Postgres run only when `TEST_PSQL_URL` is set (see `make test-db`).

pub(crate) mod test_db;
mod transaction_test;
