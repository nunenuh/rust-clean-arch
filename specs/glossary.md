# Glossary

| Term | Meaning |
|---|---|
| **Module** | A feature folder under `src/modules/` (`todo`, `user`, ...). |
| **Tier** | How much structure a module has: Basic, Standard, Rich or Bounded. See `architecture/tiers.md`. |
| **Input** | A way into a module: `apiv1`, `cli`, `jobs`, `events`, `mcp`, ... Translates, calls a usecase, translates back. No business logic. |
| **Core** | `domain` + `usecases`. The business logic. Does no IO except through traits. |
| **Output** | What core calls out to: `repositories` and `services`. Implements traits defined in `domain`. |
| **Domain** | Entities, value objects, statuses, policies, events, errors, views, and the traits for output. Depends on nothing. |
| **Entity** | A domain struct with an identity, e.g. `User`, `Todo`. |
| **Value object** | A small type that validates itself when created, e.g. `Email::parse`. Once you have one, it is valid. |
| **View** | A read-side type for lists and screens, e.g. `UserListItem`. Not an entity. |
| **Policy** | A permission rule, e.g. `can_suspend(actor, target)`. Lives in `domain`. |
| **Usecase** | One user action, e.g. `RegisterUser`. The only place that orchestrates. |
| **Step** | A private part of a flow shared by several usecases. Lives in `usecases/steps/`. |
| **Repository** | Anything that **stores** data we own: Postgres, Redis, in-memory, file, S3, cache. One trait, many backends. |
| **Service** | Anything else outside core: email, HTTP APIs, hashing, signing, rendering. A tool with no business decisions. |
| **Schema** | Request/response struct of an HTTP input. Lives in `apiv1/schemas`. A DTO for HTTP. |
| **DTO** | General term for a struct that only carries data across a boundary. In this repo HTTP DTOs are called *schemas*. |
| **DB model** | SeaORM table type (`user::Model`, `ActiveModel`). SeaORM calls it an "entity"; we don't. Lives in `src/dbase/<db>/models/`. Only repositories use it. |
| **Outbox** | The `jobs` table. A module saves jobs and events there in the same transaction as its writes; `app worker` delivers them later (ADR 0019 Events and jobs through a Postgres outbox). |
| **Job** | A message for exactly one handler, named `<module>.<verb_noun>` (`user.send_welcome_email`). |
| **Event** | A fact any module may react to, named `<module>.<past_tense>` (`user.registered`). The payload is the public contract. |
| **Actor** | Who is calling: `User`, `Agent`, `System` or `Anonymous` (`src/shared/domain/ctx.rs`). |
| **Role** | App-wide role (`Member`, `Admin`) in `shared/domain`, because every module's policies read it. |
| **TokenVerifier** | Shared trait that turns an access token into an `Actor`. Implemented by `shared/services/jwt_hs256.rs`. |
| **Ctx** | Context passed first to every usecase: actor + request id. (ADR 0007 Usecase context.) |
| **Deps** | Struct in `src/shared/deps.rs`, filled by `startup.rs` and passed to each module's `build()`: config, DB connection, clock, token verifier. Lives in `shared/` so modules never import startup. |
| **ApiError** | HTTP error body + status, in `http/error.rs`. Each module converts its own error enum into it. |
| **Error code** | Stable machine-readable code `<MODULE>_<WHAT>`, e.g. `USER_EMAIL_TAKEN`. |
| **Clock** | Trait that gives "now". Tests use `FixedClock`. |
| **Contract test** | One test suite for a trait, run against every backend, so backends behave the same. |
| **Startup** | Where everything is built once and connected: `src/startup.rs` calls each module's `build()`. Only startup code and a module's own `build()` name concrete types like `PsqlUserRepository`. |
| **AppState** | axum's shared box of built usecases, handed to handlers with `State<T>`. |
| **Platform** | `src/platform/`: config, telemetry, shutdown. The bottom layer; imports nothing of ours. |
| **Unit** | A folder that owns a `tests/` folder: each module, each submodule, each root folder (`platform`, `http`, `dbase`, `shared`, ...). |
| **ADR** | Architecture Decision Record in `specs/adr/`. Always written with number and title. |
