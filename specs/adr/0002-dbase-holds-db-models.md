# ADR 0002 DB models live in src/dbase

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
DB row structs could live in each module or in one place.

## Decision
All DB models and the pool live in `src/dbase/`. Only repositories import it.
Domain entities stay in each module's `domain`.

## Consequences
- One place to see the whole schema.
- A `UserRow` (DB) and a `User` (domain) both exist; repositories convert between them.
