# ADR 0001 Feature modules under src/modules

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
Code can be grouped by layer (all handlers together) or by feature (all of `todo` together).

## Decision
Group by feature. Each feature is a module under `src/modules/` (`health`, `todo`, `project`, `user`, `auth`).
Inside a module, code is split into input, core and output (`architecture/layers.md`).

## Consequences
- A feature change touches one folder.
- Cross-module rules are needed (ADR 0006 Calls between modules).
