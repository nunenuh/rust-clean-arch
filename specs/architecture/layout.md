# Layout: the root of src/

```
rust-clean-arch/
├── CLAUDE.md
├── specs/
├── Cargo.toml             # [workspace] members: ".", "migration"
├── migration/             # SeaORM migration crate (data/migrations.md)
├── tests/                 # integration tests (Cargo)
├── scripts/               # check-layers.sh, new-module.sh, test-new-module.sh
├── templates/module/      # `make new-module` template (guides/tooling.md)
└── src/
    ├── main.rs            # app serve | worker | migrate | <module> <command>
    ├── lib.rs             # pub fn build_app(config): for main.rs and integration tests
    ├── startup.rs         # AppState::build: one line per module
    ├── platform/          # config, telemetry, shutdown            (bottom)
    ├── dbase/             # connections + DB models per database
    ├── shared/            # module-shaped, used by 2+ modules
    ├── modules/           # features
    ├── http/              # HTTP plumbing for modules' apiv1/
    ├── cli/               # terminal plumbing: collects modules' cli/ (`app user create-admin`)
    ├── worker/            # `app worker`: delivers the outbox to modules' jobs/ and events/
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
| `cli/` | `ModuleCommand`: one clap subcommand per module with a `cli/` input | plumbing only; never by core |
| `worker/` | `Worker` loop, `Queue` on the `jobs` table, `Registry` of handlers (`registry()`: one line per module) | plumbing only; never by core or shared; may read `dbase` (the `jobs` table) |
| `tests/` | unit tests | every folder above also has its own `tests/` (`guides/testing.md`) |

## shared/

```
shared/
├── deps.rs          # Deps: what startup gives every module's build()
├── domain/          # ctx.rs (Ctx, Actor, Role), auth.rs (TokenVerifier), clock.rs, pagination.rs
├── services/        # clock_system.rs, jwt_hs256.rs (verify for everyone, issue for auth)
├── repositories/    # outbox_psql.rs: `add_messages`, used by modules' repositories inside their transaction
└── tests/
```

No `usecases` (a user action always belongs to a module). No inputs (nobody calls "shared" from outside).
A shared thing that gains business rules or needs an input becomes its own module.

## http/

```
http/
├── router.rs        # mounts /api/v1/<module> from each module's router(), middleware, /openapi.json
├── serde.rs         # double_option for PATCH bodies
├── error.rs         # common error body + codes
├── response.rs      # Envelope<T>, ListEnvelope<T>
├── extractors/      # current_user.rs (CurrentUser, PublicCtx), json.rs (ValidatedJson), parts.rs (Path, Query)
├── middleware/      # request_id.rs, trace.rs, rate_limit.rs, cors.rs
├── openapi.rs
└── tests/
```

`current_user.rs` only checks the token. Who may do what is decided in the usecase's policy.

## startup.rs

```rust
#[derive(Clone, FromRef)]          // axum: handlers take only their part, e.g. State<TodoState>
pub struct AppState {
    pub health: health::HealthState,
    pub project: project::ProjectState,
    pub todo: todo::TodoState,
    pub token_verifier: Arc<dyn TokenVerifier>,
}

pub async fn deps(config: Config) -> anyhow::Result<Deps> { /* connect Postgres, clock, JWT */ }

pub fn build(deps: &Deps) -> AppState {
    let project = project::build(deps);
    AppState {
        health: health::build(deps),
        todo: todo::build(deps, &project),      // todo needs project's public GetProject
        project,
        token_verifier: deps.token_verifier.clone(),
    }
}
```

Module routers never import `AppState`. They are generic over the state:

```rust
pub fn router<S>() -> Router<S>
where TodoState: FromRef<S>, Arc<dyn TokenVerifier>: FromRef<S>, S: Clone + Send + Sync + 'static
```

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
