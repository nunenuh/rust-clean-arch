# ADR 0014 Usecase and trait shape

- **Status:** Accepted
- **Date:** 2026-12-15

## Decision
- One struct per user action with `new(...)` and `execute(&self, ctx, input)`.
- Traits use the `async-trait` crate and are held as `Arc<dyn Trait>`. No generics for dependencies.
- Startup passes a `Deps` struct to each module's `build()`.

Details: `conventions/code-shape.md`.

## Consequences
- Short signatures; backends swap without changing usecase types.
- Small runtime cost of dynamic dispatch, irrelevant next to database calls.
