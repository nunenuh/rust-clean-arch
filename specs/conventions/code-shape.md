# Code shape

## Usecases: one struct per action

```rust
pub struct RegisterUser {
    users: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
    clock: Arc<dyn Clock>,
}

impl RegisterUser {
    pub fn new(users: Arc<dyn UserRepository>, hasher: Arc<dyn PasswordHasher>, clock: Arc<dyn Clock>) -> Self {
        Self { users, hasher, clock }
    }

    pub async fn execute(&self, ctx: &Ctx, input: RegisterInput) -> Result<User, UserError> { ... }
}
```

- Basic / Standard: all usecase structs in `usecases.rs`.
- Rich: one file per usecase in `usecases/`.
- Always `new(...)` + `execute(&self, ctx, input)`.

## Traits: async-trait + Arc<dyn>

```rust
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn get(&self, id: UserId) -> Result<Option<User>, UserError>;
    async fn insert(&self, user: &User) -> Result<(), UserError>;
}
```

- `async-trait` because native async traits don't work behind `dyn` yet.
- Dependencies are held as `Arc<dyn Trait>`, never as generics. Short signatures, easy swapping.

## Deps: what startup gives each module

```rust
// src/shared/deps.rs  (in shared/, so modules never import startup.rs)
#[derive(Clone)]
pub struct Deps {
    pub config: Arc<Config>,
    pub psql: DatabaseConnection,
    pub clock: Arc<dyn Clock>,
    pub token_verifier: Arc<dyn TokenVerifier>,
    pub access_tokens: Arc<JwtHs256>,   // same key; only `auth` issues with it
}
```

Add a field only when a second module needs it (e.g. a mailer when `user` and `auth` both send email),
or when it is the same resource as a field already there (`access_tokens` is the key behind `token_verifier`;
building a second copy in `auth` would duplicate the secret check).

## build and build_with

Every module's `mod.rs` has:

```rust
pub fn build(deps: &Deps) -> ProjectState { /* real backends */ build_with(repo, deps.clock.clone()) }

// A module that calls another module's usecase (ADR 0006 Calls between modules) also takes
// that module's built state, so startup.rs builds them in order:
pub fn build(deps: &Deps, project: &ProjectState) -> TodoState { ... }

/// Same as `build`, with outputs chosen by the caller (tests pass in-memory repositories and fakes).
pub(crate) fn build_with(todos: Arc<dyn TodoRepository>, ..., clock: Arc<dyn Clock>) -> TodoState { ... }
```

Usecase tests build the whole module state with `build_with`, so they test exactly what production wires.

## Shared steps in Standard modules

A step used by several usecases is a private `async fn` at the top of `usecases.rs`
(example: `load_accessible` in `modules/todo/usecases.rs`). In Rich modules it moves to `usecases/steps/`.

## IDs and time

```rust
pub struct UserId(pub Uuid);          // Uuid::now_v7(): sorted by creation time
pub created_at: DateTime<Utc>,        // chrono, always UTC
```

- One ID type per entity (`UserId`, `TodoId`). The compiler stops mixing them up.
- "Now" always comes from `Clock`, never `Utc::now()` inside core.

## Validation: two places

| Kind | Where | Example |
|---|---|---|
| Format (required, length, email shape) | schema, `validator` derive | `#[validate(email)] pub email: String` |
| Business rule (normalised email, unique, allowed status) | domain value object / usecase | `Email::parse(s)?`, `exists_by_email` |

```rust
#[derive(Deserialize, Validate)]
pub struct RegisterReq {
    #[validate(email)] pub email: String,
    #[validate(length(min = 8))] pub password: String,
}
```

Handlers take `ValidatedJson<T>` (`http/extractors/json.rs`), which returns a uniform 422.
Request schemas carry `#[serde(deny_unknown_fields)]`: a misspelt or extra field is an error, not silently ignored.

A PATCH that changes nothing (`{}`, or the same values) writes nothing: `apply` returns whether anything
changed, and the usecase returns the entity as it is. `updated_at` and `version` stay.

## anyhow vs typed errors

| Where | Error type |
|---|---|
| `main.rs`, `startup.rs`, root `cli/` | `anyhow::Result` |
| everything else | typed `thiserror` enums |

## Secrets and logging

```rust
pub jwt_secret: SecretString,                       // secrecy: cannot be printed by accident

#[instrument(skip(self, input), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
pub async fn execute(&self, ctx: &Ctx, input: RegisterInput) -> Result<User, UserError> { ... }
```

- `tracing` everywhere; `#[instrument]` on every `execute`, with `request_id` and `actor` (`user:<id>`, `system`; ids only, never emails).
- Never log passwords, tokens, secrets or full request bodies.

## Config

`dotenvy` + `config` into one typed `Config` with sections (`platform/config.rs`):

```
PSQL_URL=postgres://...
JWT__SECRET=...
JWT__ACCESS_TTL_MINUTES=15
SMTP__HOST=...
```

Modules read their section from `deps.config`. Config is read once at startup.
