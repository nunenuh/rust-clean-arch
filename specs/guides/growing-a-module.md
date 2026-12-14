# Growing a module

Add each piece **when its trigger shows up**, not before.

| Trigger | Add | Where |
|---|---|---|
| Two usecases repeat the same steps | steps | `usecases/steps/` |
| One action writes to 2+ tables | writes saved together | ADR 0008 Transactions |
| List/search screens need joins the entity doesn't fit | read-side queries returning views | `repositories/queries/`, `domain/views.rs` |
| Reads are slow | cache wrapper around the real repository | `repositories/<entity>_cached.rs` |
| Other modules must react to this one | events | `domain/events.rs` |
| This module must react to others | event handlers | `events/` |
| Permission checks repeat across usecases | policies | `domain/policies.rs` |
| Module needs its own settings | module config | `config.rs` |
| Work must happen later or on a schedule | jobs | `jobs/` |
| Admin/ops command needed | cli | `cli/` |
| Breaking API change | new version | `apiv2/` |
| Too big for one module | Bounded tier | `architecture/tiers.md` |

Shared mechanisms (event bus, job queue, rate limiting, request id) live outside modules.
Modules only use them. Pending: root of `src/` discussion.
