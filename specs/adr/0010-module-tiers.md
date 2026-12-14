# ADR 0010 Module tiers: Basic, Standard, Rich, Bounded

- **Status:** Accepted
- **Date:** 2026-12-15

## Decision
Each module has a tier: Basic, Standard, Rich or Bounded (`architecture/tiers.md`).
Start at the lowest tier that fits. Move up only on a trigger. Moving up never breaks callers.

## Consequences
- Small modules stay small.
- The tier name tells you what structure to build.
