# CLAUDE.md

This repo is a guide for writing Rust backends (axum) in a custom Clean Architecture.

Before writing or changing code:
1. Read `specs/README.md`, then `specs/glossary.md`.
2. Read `specs/architecture/` before creating or changing a module.
3. Pick the module's tier from `specs/architecture/tiers.md`. Start at the lowest tier that fits.
4. If a change breaks an Accepted ADR in `specs/adr/`, write a new ADR first. Never change the rule silently.
5. Spec changes go in the same commit as the code they describe.
