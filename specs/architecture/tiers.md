# Tiers

The tier is chosen **per module**. Start at the lowest tier that fits. Move up only when a trigger fires.

| | **Basic** | **Standard** | **Rich** | **Bounded** |
|---|---|---|---|---|
| Typical case | CRUD, read-only, health | business rules, statuses | many flows, side effects | its own subsystem |
| Example | `health`, `tag` | `project`, `todo` | `user` | `billing` |
| Shape | every part a single file | some parts are folders | every part a folder | submodules |
| Domain | entity + errors | + values, status methods | + policies, events, views | + public contracts |
| Usecases | one file, thin | one file | folder + `steps/` | per submodule |
| Repositories | one backend | 2+ backends, contract tests | + `queries/`, cache | own DB schema |
| Services | none | a few | many | many |
| Inputs | `apiv1` | `apiv1` | + jobs, cli, events | + consumers, webhooks, ... |
| Other modules | none | lookup trait | + events | public API and events only |
| Tests | `tests/` folder | `tests/` folder | `tests/` folder | `tests/` per submodule |

## Basic

```
modules/tag/
  mod.rs  domain.rs  usecases.rs  repositories.rs
  apiv1/  handler.rs  schemas.rs
  tests/  mod.rs  usecases_test.rs
```

Usecases exist even when thin. They are where rules go later.
Reference: `src/modules/health/`.

## Standard

```
modules/todo/
  mod.rs  domain.rs  usecases.rs  repositories.rs  services.rs
  apiv1/  mod.rs  handler.rs  schemas.rs  errors.rs
  tests/  mod.rs  fakes.rs  domain/  usecases/  repositories/ (todo_memory.rs, todo_contract.rs)
```

Reference: `src/modules/project/` and `src/modules/todo/`.

```
```

## Rich

See the example in `module-layout.md`.

## Bounded

```
modules/billing/
  mod.rs           # public API: the only thing other modules may use
  contracts/       # public types and events other modules may see
  subscriptions/   # submodule, its own tier
  invoices/        # submodule
  payments/        # submodule
  shared/          # shared inside billing only
```

- Other modules see only `mod.rs` and `contracts/`.
- Own DB schema. Other modules never read its tables.
- Talks only through its public API and events.
- Ready to become its own crate in a Cargo workspace.

## Triggers

| Trigger | Move |
|---|---|
| First rule beyond format checks (status, ownership) | Basic → Standard |
| Repeated steps, writes to 2+ tables, background work, more than ~8 usecases | Standard → Rich |
| More than ~15 usecases, own vocabulary, separate team, own schema, others reach into its internals | Rich → Bounded |

Moving up never breaks callers: files become folders with the same name, and `mod.rs` keeps the same public API.
