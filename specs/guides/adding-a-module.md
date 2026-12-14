# Adding a module

1. Pick the tier (`architecture/tiers.md`). Usually **Basic** or **Standard**.
2. Run `just new-module <name> <tier>` (`guides/tooling.md`), then register it in `src/modules/mod.rs`.
3. **domain**: entity, errors, and one trait per output the module needs.
4. **usecases**: one usecase per user action, following the 7 phases (`architecture/layers.md`).
5. **repositories**: implement the repository trait. Start with one backend.
6. **services**: only if the module needs a tool (email, hashing, an external API).
7. **apiv1**: `schemas.rs` (Req/Resp + `From` conversions), `handler.rs` (`router()`), `errors.rs` (module error → `ApiError`), `ApiDoc` for OpenAPI.
8. **tests/**: always a folder, mirroring source paths (`guides/testing.md`).
9. Add `pub fn build(deps: &Deps) -> <Name>State` in the module's `mod.rs`: repositories → services → usecases.
10. Add one line to `src/startup.rs` and mount `router()` in `src/http/router.rs`.

Check before finishing:
- [ ] `domain` imports no axum, sea-orm, serde_json
- [ ] usecases take `domain` types, never schemas or DB rows
- [ ] handlers call only usecases
- [ ] `mod.rs` exports only domain types, usecases and `router()`
