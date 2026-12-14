# Layout: the root of src/

```
rust-clean-arch/
├── CLAUDE.md
├── specs/
├── Cargo.toml             # [workspace] members: ".", "migration"
├── migration/             # SeaORM migration crate (data/migrations.md)
├── tests/                 # integration tests (Cargo)
└── src/
    ├── main.rs            # app serve | worker | migrate | <module> <command>
    ├── lib.rs             # pub fn build_app(config): for main.rs and integration tests
    ├── startup.rs         # AppState::build: one line per module
    ├── platform/          # config, telemetry, shutdown            (bottom)
    ├── dbase/             # connections + DB models per database
    ├── shared/            # module-shaped, used by 2+ modules
    ├── modules/           # features
    ├── http/              # HTTP plumbing for modules' apiv1/
    └── tests/             # unit tests for main.rs, lib.rs, startup.rs
```

Kept flat on purpose: no `infra/` folder. Modules' repositories and services are infrastructure too, so an `infra/` folder could never hold all of it.

## What each folder is for

| Folder | Holds | Rule |
|---|---|---|
| `platform/` | `config.rs`, `telemetry.rs`, `shutdown.rs` | imports nothing of ours; everything may import it |
| `startup.rs` | `AppState`, `build(config)` | calls each module's `build(&deps)`; one line per module |
| `dbase/` | pools and DB models, per database | only repositories import it (`data/dbase.md`) |
| `shared/` | things 2+ modules need | module layout without usecases or inputs; never imports `modules/` |
| `modules/` | features | `architecture/module-layout.md`, `architecture/tiers.md` |
| `http/` | router, error, response envelope, extractors, middleware, openapi | used only by modules' HTTP inputs; never by core |
| `tests/` | unit tests | every folder above also has its own `tests/` (`guides/testing.md`) |

## shared/

```
shared/
├── domain/          # ctx.rs (Ctx, Actor), pagination.rs, events.rs, jobs.rs, traits.rs (Clock, Mailer, UnitOfWork)
├── repositories/    # outbox_psql.rs, jobs_psql.rs
├── services/        # clock_system.rs, mailer_smtp.rs
└── tests/
```

No `usecases` (a user action always belongs to a module). No inputs (nobody calls "shared" from outside).
A shared thing that gains business rules or needs an input becomes its own module.

## http/

```
http/
├── router.rs        # mounts /api/v1/<module> from each module's router(), adds middleware, /docs
├── error.rs         # common error body + codes
├── response.rs      # Envelope<T>, ListEnvelope<T>
├── extractors/      # current_user.rs (JWT → Ctx), ctx.rs, json.rs (validated JSON)
├── middleware/      # request_id.rs, trace.rs, cors.rs, rate_limit.rs
├── openapi.rs
└── tests/
```

`current_user.rs` only checks the token. Who may do what is decided in the usecase's policy.

## startup.rs

```rust
pub async fn build(config: &Config) -> Result<AppState> {
    let deps = Deps::connect(config).await?;   // pools, clock, mailer, event bus
    Ok(AppState {
        health: modules::health::build(&deps),
        todo:   modules::todo::build(&deps),
        user:   modules::user::build(&deps),
    })
}
```

Each module's `build()` (in its `mod.rs`) creates its repositories → services → usecases.
The backend (psql or memory) is picked from `deps`/config. `serve`, `worker` and CLI commands all use the same `AppState`.

## Who may import whom

| ↓ imports → | platform | dbase | shared | modules | http | startup |
|---|---|---|---|---|---|---|
| platform | — | ❌ | ❌ | ❌ | ❌ | ❌ |
| dbase | ✅ | — | ❌ | ❌ | ❌ | ❌ |
| shared | ✅ | repositories only | — | ❌ | ❌ | ❌ |
| modules (core) | ❌ | ❌ | ✅ | public API only | ❌ | ❌ |
| modules (repositories) | ❌ | ✅ | ✅ | — | ❌ | ❌ |
| modules (apiv1) | ❌ | ❌ | ✅ | — | ✅ | ❌ |
| modules (`build()`) | ✅ | ✅ | ✅ | — | ❌ | ❌ |
| http | ✅ | ❌ | ✅ | routers only | — | AppState |
| startup | ✅ | ✅ | ✅ | `build()` only | ❌ | — |

Growth of the root over time: `guides/growing-the-app.md`.
