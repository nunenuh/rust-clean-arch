# Inside a module

## The parts

| Part | Category | Holds |
|---|---|---|
| `domain` | core | entities, values, status, policies, events, views, errors, traits |
| `usecases` | core | one file per user action, `steps/` for shared steps, `admin/` etc. for groups |
| `repositories` | output | storage backends, `queries/` for read-side |
| `services` | output | tools: email, HTTP clients, hashing, signing |
| `apiv1` | input | `handler` + `schemas` |
| `tests/` | support | unit tests, always a folder (see `guides/testing.md`) |
| `config.rs` | support | module settings (when needed) |

## File or folder: same name

One thing → a file. Several → a folder with the same name.

| Single | Several |
|---|---|
| `domain.rs` | `domain/` |
| `usecases.rs` | `usecases/` |
| `repositories.rs` | `repositories/` |
| `services.rs` | `services/` |

`usecases.rs` and `usecases/mod.rs` are the same module path in Rust.
Moving from file to folder re-exports from `mod.rs`, so no import breaks.

`apiv1` is always a folder: `apiv1/handler.rs` + `apiv1/schemas.rs`.
When it grows: `apiv1/handlers/` and `apiv1/schemas/`.

## File names in repositories and services

`<what>_<technology>.rs`

| File | Type |
|---|---|
| `repositories/user_psql.rs` | `PsqlUserRepository` |
| `repositories/token_redis.rs` | `RedisTokenRepository` |
| `repositories/avatar_s3.rs` | `S3AvatarStorage` |
| `services/mailer_smtp.rs` | `SmtpMailer` |
| `services/hasher_argon2.rs` | `Argon2Hasher` |

## Inputs (allowed entry points)

All follow the same shape: translate in → call a usecase → translate out.

| Folder | Triggered by | Sync / async |
|---|---|---|
| `apiv1/`, `apiv2/` | HTTP request | sync |
| `cli/` | terminal command | sync |
| `mcp/` | AI agent tool call | sync |
| `grpc/`, `graphql/`, `ws/` | other protocols | sync |
| `jobs/` | timer or job queue | async |
| `events/` | our own events from other modules | async |
| `consumers/` | external message broker | async |
| `webhooks/` | signed HTTP from a third party | async |

Most modules only have `apiv1/`. A new kind of input needs an ADR first.

## Example: a Rich module

```
modules/user/
├── mod.rs                       # public API + build(deps); #[cfg(test)] mod tests;
├── config.rs
├── domain/
│   ├── entity.rs                # User, NewUser, UserPatch
│   ├── values/                  # email.rs, username.rs, password.rs  (Role is in shared/domain)
│   ├── status.rs                # UserStatus + allowed transitions
│   ├── tokens.rs
│   ├── policies.rs              # can_suspend, can_change_role
│   ├── events.rs                # UserRegistered, EmailVerified
│   ├── views.rs                 # UserListItem
│   ├── errors.rs                # UserError
│   └── traits.rs                # UserRepository, TokenRepository, AvatarStorage,
│                                # Mailer, PasswordHasher, Clock
├── usecases/
│   ├── register.rs  verify_email.rs  change_password.rs  ...
│   ├── admin/                   # list_users.rs, change_role.rs, suspend_user.rs
│   └── steps/                   # issue_verification.rs, revoke_sessions.rs
├── repositories/
│   ├── user_psql.rs  user_cached.rs
│   ├── token_psql.rs  token_redis.rs
│   ├── avatar_s3.rs  avatar_file.rs
│   └── queries/                 # user_list_psql.rs, user_stats_psql.rs
├── services/
│   ├── hasher_argon2.rs  token_generator.rs  email_templates.rs
├── jobs/                        # send_email.rs, purge_unverified.rs
├── cli/                         # create_superuser.rs
├── events/                      # on_project_deleted.rs
├── apiv1/
│   ├── handlers/                # public.rs, me.rs, admin.rs
│   └── schemas/                 # requests.rs, responses.rs
└── tests/
    ├── mod.rs  fakes.rs
    ├── domain/        email_test.rs ...
    ├── usecases/      register_test.rs ...
    └── repositories/  user_memory.rs  user_contract.rs
```
