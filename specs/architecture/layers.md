# Layers: input, core, output

```
       INPUT                       CORE                     OUTPUT
 (the world calls us)       (business logic)         (we call the world)

 apiv1  cli  jobs           ┌──────────────────┐      repositories
 events webhooks    ─────►  │ usecases (+steps)│ ───► services
 consumers ws grpc mcp      │ domain           │
                            └──────────────────┘
                 STARTUP builds and connects everything (src/startup.rs)
```

Both arrows point **into** core. Input calls usecases. Output implements traits that core defines. Core depends on nothing.

## Who owns the contracts

| Contract | Shape | Owned by |
|---|---|---|
| Input contract | `usecase.execute(ctx, Input) -> Result<T, ModuleError>` | `usecases/` |
| Output contract | traits: `UserRepository`, `Mailer`, `Clock` | `domain/` |

Usecases are concrete structs, not traits. Test inputs against the real usecase with in-memory repositories.

## Input

- Parse its own format, check auth, build `Actor`, call one usecase, format the result.
- Owns its own types (`apiv1/schemas`, CLI args, MCP params).
- Never holds business logic. Never calls repositories or services.
- **Sync inputs** (apiv1, cli, mcp, grpc, ws): caller waits.
- **Async inputs** (jobs, events, consumers, webhooks): may arrive twice. See ADR 0009 Idempotent async inputs.

## Core

- `domain`: types and rules. No IO, no framework imports.
- `usecases`: one file per user action. Follows the 7 phases below.
- Never converts to or from schemas or DB rows. Takes and returns domain types.

## Output

| | Holds | Trait |
|---|---|---|
| **repositories** | storage we own: Postgres, Redis, memory, file, S3, cache | always, in `domain` |
| **services** | everything else: email, HTTP APIs, hashing, signing, rendering | network services: always. Pure services: only if tests must replace them (slow or random) |

### What a service may and may not do

| May | Must not |
|---|---|
| hash, sign, encrypt, generate, render | call a repository |
| send email/SMS, call an external API | call a usecase |
| hold config (secret, host, cost) | call another service |
| take and return domain types or primitives | keep data between calls |
| | make business decisions or know which flow it is in |

A service is named after a technique: `Hasher`, `JwtSigner`, `Mailer`, `StripeClient`.
If its method sounds like a user action (`register_user`), it is a usecase.

### Four questions, in order

1. Does it keep or fetch data we own? → **repository**
2. Is it a rule about one entity's own state? → **domain** (method on the entity)
3. Is it the steps of one user action? → **usecase**
4. Is it one technical capability with no business decision? → **service**

## The 7 phases of a usecase

Skip phases you don't need. Don't reorder them.

| # | Phase | Calls | Rule |
|---|---|---|---|
| 1 | Validate | domain value objects | fail before any IO |
| 2 | Load / check | repositories (read) | fetch what decisions need |
| 3 | Decide | domain methods, policies | business rules, no IO |
| 4 | Compute | services (pure) | hash, sign, render |
| 5 | Write | repositories, together | all writes succeed or none (ADR 0008 Transactions); jobs and events are saved here too, in the outbox (ADR 0019) |
| 6 | After commit | network services, or the worker delivering the outbox | email and anything slow or flaky |
| 7 | Return | domain type | the input shapes the response |

Two rules that prevent most bugs:
- **No network calls during phase 5.** Send email after the writes, through a job.
- **Decide before you write.** All business `if`s are in phases 1–4.

## Data at each edge

| Edge | Type | Converted by |
|---|---|---|
| world → input | `RegisterReq`, CLI args, MCP params | input |
| input → core | `RegisterInput` + `Ctx` | input |
| inside core | `User`, `Email`, `UserStatus` | nobody |
| core → storage | `user::Model` (`src/dbase/psql/models`) | repository |
| core → world | `UserResp`, CLI text, MCP JSON | input |

Whoever is further out does the conversion. Core never converts.

## Errors at each edge

```
output   SeaORM / SMTP / Redis error  → mapped by output to ModuleError (+ Unavailable)
core     ModuleError: NotFound, EmailTaken, ...  (business meaning, no status codes)
input    → 404 / 409 / 503, CLI exit code, MCP error
```
