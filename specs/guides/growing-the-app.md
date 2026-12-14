# Growing the app (root of src/)

Same idea as module tiers: start minimal, add a piece only when its trigger fires. Growing never moves existing code, except the move to a workspace.

## Stages

**Basic app**: 1–3 modules, HTTP only, one database.
```
src/  main.rs lib.rs startup.rs  platform/  http/  dbase/psql/  modules/  tests/
```

**Standard app**: several modules share things, background work.
```
+ shared/        + worker/ (jobs, event handlers)        + dbase/redis/
+ http/extractors/, http/middleware/ as folders
```

**Rich app**: several input types, several databases.
Each input type a module uses gets plumbing at the root, like `http/`:

| Root plumbing | Serves module input |
|---|---|
| `http/` | `apiv1/`, `apiv2/`, `webhooks/` |
| `grpc/` | `grpc/` |
| `mcp/` | `mcp/` |
| `worker/` | `jobs/`, `events/`, `consumers/` |
| `cli/` | `cli/` (clap root collecting every module's commands) |

**Workspace**: Bounded modules, slow builds, several binaries.
```
crates/  platform/ dbase/ shared/ http/ modules/ billing/ (Bounded → own crate) app/ (main, startup)
```
The compiler then enforces import rules: a crate can't import what it doesn't depend on.

## Triggers

| Trigger | Add |
|---|---|
| A 2nd module needs the same thing | `shared/` |
| First job, event handler or broker consumer | `worker/` + `app worker` |
| First module `cli/` command | root `cli/` |
| First module with `grpc/` or `mcp/` | root `grpc/` / `mcp/` |
| A 2nd database or Redis | `dbase/mysql/`, `dbase/redis/` |
| Config gets many sections | `platform/config.rs` → `platform/config/` |
| A file in `http/` gets long | file → folder |
| A shared thing gets business rules or needs an input | promote it to its own module |
| Slow compile, a Bounded module, or a 2nd deployable binary | Cargo workspace (needs an ADR) |

## Rules

1. Root plumbing exists only if a module uses that input.
2. Root plumbing never holds business logic.
3. `startup.rs` stays one line per module.
4. Every new root folder gets its own `tests/`.
