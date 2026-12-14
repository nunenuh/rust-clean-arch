# ADR 0009 Idempotent async inputs

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
Jobs, events, consumers and webhooks may deliver the same message twice.

## Decision
Every async input must be safe to run twice with the same message
(processed-message check, or a natural unique key). Failed messages retry, then go to a dead-letter store.
