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
| `guides/deploy.md` | Draft |

## Reference code

| Tier | Module | Proves |
|---|---|---|
| Basic | `src/modules/health/` | smallest full module: domain, usecase, repository, apiv1, tests |
| Standard | `src/modules/project/` | CRUD, value object, policy, pagination, contract tests on memory + Postgres |
| Standard | `src/modules/todo/` | entity rules (start/stop/done), shared step, calling another module (ADR 0006 Calls between modules) |
| Standard | `src/modules/auth/` | login, rotating refresh tokens with reuse detection, logout; a write pair in one transaction (ADR 0008 Transactions); calls `user` through `UserDirectory` |
| Standard + `events/` | `src/modules/project/events/` | reacting to another module's event (`user.registered` → Inbox project), idempotent by a fixed id |
| Template | `templates/module/` | `make new-module NAME=note`: a Standard module generated, wired in and tested (CI generates five and runs their tests) |
| Rich | `src/modules/user/` | every part a folder, `usecases/steps/` and `usecases/admin/`, policies, Argon2 hashing service, `cli/` input (`app user create-admin`), `jobs/` input, outbox messages saved with the user, mailer (SMTP or log) |

## Not proven in code yet

These rules are written but have no reference code. Build them with care and update the specs:
- none right now

## Known gaps in the reference code

Small, deliberate shortcuts. Fix them before production use:
- `specs/guides/security.md` "Accepted risks": register reveals taken emails, admin demotion race, no per-account login limit

## Open decisions

None. New questions become new ADRs.
