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
// src/startup.rs
pub struct Deps {
    pub config: Arc<Config>,
    pub psql: DatabaseConnection,
    pub redis: Option<RedisPool>,
    pub clock: Arc<dyn Clock>,
    pub mailer: Arc<dyn Mailer>,
}

// modules/user/mod.rs
pub fn build(deps: &Deps) -> UserState { ... }
```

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

## anyhow vs typed errors

| Where | Error type |
|---|---|
| `main.rs`, `startup.rs`, root `cli/` | `anyhow::Result` |
| everything else | typed `thiserror` enums |

## Secrets and logging

```rust
pub jwt_secret: SecretString,                       // secrecy: cannot be printed by accident

#[instrument(skip(self, input), fields(actor = ?ctx.actor, request_id = %ctx.request_id))]
pub async fn execute(&self, ctx: &Ctx, input: RegisterInput) -> Result<User, UserError> { ... }
```

- `tracing` everywhere; `#[instrument]` on every `execute`.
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
