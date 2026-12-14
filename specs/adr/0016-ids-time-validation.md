# ADR 0016 IDs, time and validation

- **Status:** Accepted
- **Date:** 2026-12-15

## Decision
- IDs: UUID v7, one ID type per entity (`UserId(Uuid)`).
- Time: `chrono::DateTime<Utc>`, "now" only from `Clock`.
- Validation: format in schemas (`validator`), rules in domain value objects and usecases.
