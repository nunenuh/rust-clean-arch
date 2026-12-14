# ADR 0012 Schemas live in the input

- **Status:** Accepted
- **Date:** 2026-12-15

## Decision
HTTP request/response structs ("schemas", a kind of DTO) live in `apiv1/schemas`.
They convert to and from domain types with `From`. Usecases never see them.

## Consequences
- `apiv2` can change the JSON shape without touching core.
