# ADR 0006 Calls between modules

- **Status:** Accepted
- **Date:** 2026-12-15

## Decision
- The module that needs something defines a small trait in its own `domain` (e.g. `todo`'s `ProjectLookup`).
- Its adapter lives in its own `services/` and calls only the other module's public API.
- No cycles. Two modules that need each other use events.

## Consequences
- Each module states exactly what it needs.
- One extra trait per dependency.
