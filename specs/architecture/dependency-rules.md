# Dependency rules

## Who may call whom

| Caller ↓ / may call → | usecase | steps | domain | service | repository | event / job queue |
|---|---|---|---|---|---|---|
| input | ✅ | ❌ | types only | ❌ | ❌ | ❌ |
| usecase | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ |
| steps | ❌ | ❌ | ✅ | ✅ | ✅ | ✅ |
| service | ❌ | ❌ | ✅ | ❌ | ❌ | ❌ |
| repository | ❌ | ❌ | ✅ | ❌ | ❌ | ❌ |
| domain | ❌ | ❌ | ✅ | ❌ | ❌ | ❌ |

Usecases never call other usecases. Shared steps go in `usecases/steps/`.

## Allowed imports

| Part | May import | Must not import |
|---|---|---|
| `domain` | `std`, `uuid`, `chrono`, `thiserror`, other modules' public domain types | axum, sea-orm, serde_json, redis, any output |
| `usecases` | own `domain`, `shared` traits | axum, sea-orm, schemas, DB models |
| `repositories` | own `domain`, `src/dbase`, sea-orm, redis, ... | axum, usecases |
| `services` | own `domain`, external crates; an ADR 0006 Calls between modules adapter may also call another module's public usecase | axum, own usecases, repositories |
| inputs (`apiv1`, ...) | own `usecases` + `domain` types, axum / clap / ... | repositories, services, DB models |

## Between modules

Another module is just an output (ADR 0006 Calls between modules).

```
todo core ──► trait ProjectLookup        (in todo/domain: todo owns what it needs)
                     ▲ implements
todo/services/project_lookup.rs ──► project's public API (project/mod.rs)
```

- The module that needs something owns the trait, sized to what it needs.
- The adapter lives in that module's output side.
- It calls only what the other module exports from `mod.rs`.
- No cycles. If two modules need each other, use events.
- Bounded modules are reached only through their public API and events.

## What a module exports (`mod.rs`)

- Public: domain types, usecases, `router()` / input entry functions.
- Private: repositories, services, steps, schemas, DB models.
