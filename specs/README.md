# Specs

Rules for how this codebase is laid out and how Clean Architecture is written in it.
These are rules, not feature descriptions.

**In one line:** Clean Architecture in vertical slices (feature modules), with a functional core and IO at the edges.

## Reading order

1. `glossary.md`: the words we use
2. `architecture/layers.md`: input, core, output, and the 7 phases of a usecase
3. `architecture/dependency-rules.md`: who may call whom
4. `architecture/layout.md`: the root of `src/`
5. `architecture/module-layout.md`: what is inside a module
6. `architecture/tiers.md`: Basic, Standard, Rich, Bounded
7. `guides/`: how to add, grow and test a module

## Status of each file

| File | Status |
|---|---|
| `glossary.md` | Draft |
| `architecture/layers.md` | Draft |
| `architecture/dependency-rules.md` | Draft |
| `architecture/module-layout.md` | Draft |
| `architecture/tiers.md` | Draft |
| `architecture/layout.md` | Draft |
| `guides/growing-the-app.md` | Draft |
| `conventions/naming.md` | Draft |
| `conventions/errors.md` | Draft |
| `conventions/responses.md` | Draft |
| `conventions/code-shape.md` | Draft |
| `conventions/api.md` | Draft |
| `data/dbase.md` | Draft |
| `data/migrations.md` | Draft |
| `guides/adding-a-module.md` | Draft |
| `guides/growing-a-module.md` | Draft |
| `guides/testing.md` | Draft |
| `guides/security.md` | Draft |
| `guides/tooling.md` | Draft |

## Open decisions

None. All ADRs are Accepted. New questions become new ADRs.
