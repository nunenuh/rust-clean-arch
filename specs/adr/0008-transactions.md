# ADR 0008 Transactions

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
Sometimes several writes must all succeed or all be undone (e.g. user + verification token).
The usecase decides which writes belong together, but must not see SeaORM types.

## Decision
- Basic and Standard: one repository method does the combined write, or there is only one write.
- Rich and Bounded: a unit-of-work trait in `shared/`, implemented per backend.
- Never pass a SeaORM `DatabaseTransaction` through usecase signatures.
- Repositories use SeaORM's `ConnectionTrait`, so the same code runs inside or outside a transaction.

## Open
Exact unit-of-work shape, to be proven in code.
