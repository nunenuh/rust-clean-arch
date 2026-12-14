# ADR 0005 Repositories store data, services do everything else

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
Output code needs a clear split. "Gateway" was rejected as a confusing name.

## Decision
- **Repository**: storage we own (Postgres, Redis, memory, file, S3, cache). One trait, many backends.
- **Service**: everything else (email, external APIs, hashing, signing, rendering). No business decisions, no repository calls.
- Network services always have a trait in `domain`. Pure services have a trait only if tests must replace them.

## Consequences
- `services` mixes pure tools and network clients; the trait rule keeps tests simple.
- Backends can be swapped without touching core.
