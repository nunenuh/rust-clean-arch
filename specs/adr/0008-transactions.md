# ADR 0008 Transactions

- **Status:** Accepted (revised after the reference code)
- **Date:** 2026-12-15

## Context
Sometimes several writes must all succeed or all be undone (e.g. user + verification token).
The usecase decides which writes belong together, but must not see SeaORM types.

## Decision
- Writes that belong together are **one repository method** that runs them in one SeaORM transaction
  (`db.begin()` … `commit()`). Example name: `insert_with_token(user, token)`.
- Never pass a SeaORM `DatabaseTransaction` through usecase signatures.
- A general unit-of-work trait is **not** used yet. Add one (with a new ADR) only when a real flow needs
  writes from two different repositories in one transaction.

## Proven
`src/dbase/tests/transaction_test.rs` runs on real Postgres: a failed second write undoes the first;
a commit saves both.
