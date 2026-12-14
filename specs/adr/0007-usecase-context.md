# ADR 0007 Usecase context

- **Status:** Accepted
- **Date:** 2026-12-15

## Decision
Every usecase takes `&Ctx` first:

```rust
pub struct Ctx { pub actor: Actor, pub request_id: RequestId }
pub enum Actor { User { id, role }, Agent { id, role }, System }
```

Each input builds the `Ctx` from its own auth (JWT, MCP token, CLI = System).
"Now" comes from the `Clock` trait, not from `Ctx`.

## Consequences
- Permission checks work the same from every input.
- Logs carry the request id across layers.
