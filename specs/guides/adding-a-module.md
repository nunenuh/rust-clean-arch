# Adding a module

1. Pick the tier (`architecture/tiers.md`). Usually **Basic** or **Standard**.
   Copy the shape of the reference module for that tier: `src/modules/health/` (Basic), `src/modules/project/` or `src/modules/todo/` (Standard).
2. **Standard:** run `make new-module NAME=<singular> [PLURAL=<plural>]` (`guides/tooling.md`). It creates every
   file below, wires the module in (steps 9 and 10) and its tests pass. Then change the entity to fit.
   **Basic or Rich:** copy the reference module and do every step by hand.
3. **domain**: entity, errors, and one trait per output the module needs.
4. **usecases**: one usecase per user action, following the 7 phases (`architecture/layers.md`).
5. **repositories**: implement the repository trait. Start with one backend.
6. **services**: only if the module needs a tool (email, hashing, an external API).
7. **apiv1**: `schemas.rs` (Req/Resp + `From` conversions), `handler.rs` (`router()`), `errors.rs` (module error → `ApiError`), `ApiDoc` for OpenAPI.
8. **tests/**: always a folder, mirroring source paths (`guides/testing.md`).
9. Add `pub fn build(deps: &Deps) -> <Name>State` and `pub(crate) fn build_with(...)` in the module's `mod.rs` (`conventions/code-shape.md`).
10. Add a field to `AppState` and one line in `startup::build`; mount `router()` in `src/http/router.rs`; merge its `ApiDoc` in `src/http/openapi.rs`.

Check before finishing:
- [ ] `domain` imports no axum, sea-orm, serde_json
- [ ] usecases take `domain` types, never schemas or DB rows
- [ ] handlers call only usecases
- [ ] `mod.rs` exports only domain types, usecases and `router()`
