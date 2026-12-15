# ADR 0019 Events and jobs through a Postgres outbox

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
Some work must happen after a write but not inside the request: send the welcome email, let
other modules react to a new user, purge old tokens every day. `architecture/layers.md` puts
the job queue in phase 6 (after commit). But a crash between "commit" and "enqueue" would lose
the job, and a network call inside the transaction breaks the rule "no network calls during
phase 5". ADR 0008 Transactions allows one repository method per group of writes.

## Decision
- **One table, `jobs`, is both outbox and queue.** A row is a message: `kind`, JSON `payload`,
  `run_at`, `attempts`, `status` (`pending`, `done`, `dead`), `last_error`, optional unique `dedupe_key`.
- **Messages are saved with the writes that cause them**, in the same transaction, by one
  repository method (ADR 0008 Transactions still holds): `insert(&user, &messages)`.
  Phase 5 writes the message; phase 6 is the worker delivering it after commit.
- **Two kinds of message:**
  - **job**: addressed to one handler, named `<module>.<verb_noun>` (`user.send_welcome_email`).
  - **event**: a fact, broadcast to every module that subscribes, named `<module>.<past_tense>`
    (`user.registered`). The publisher never knows who listens.
- **Domain events are plain structs** in the publisher's `domain/events.rs`. The repository turns
  them into `kind` + JSON. The payload is the public contract; subscribers parse it in their own
  `events/` input and never import the publisher's types.
- **`app worker`** (root `src/worker/`) claims due rows with `FOR UPDATE SKIP LOCKED`, runs the
  handler(s), then marks `done`; on error it retries with backoff, and after `max_attempts` marks the
  row `dead` (the dead-letter store) with the error.
- **Handlers are inputs** (`jobs/`, `events/`): parse the payload, build `Ctx::system()`, call one usecase.
  An event row runs every subscriber; if one fails, all run again on retry, so every handler must be
  safe to run twice (ADR 0009 Idempotent async inputs).
- **Scheduled jobs**: the worker enqueues them with a `dedupe_key` per period (one per day), so several
  workers never double-schedule.

## Consequences
- No broker to run: Postgres is enough until throughput says otherwise. A broker later replaces
  only the worker and the outbox reader; modules don't change.
- Delivery is at-least-once; handlers carry the idempotency cost.
- Polling adds up to one poll interval of delay.
