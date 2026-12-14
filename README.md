# rust-clean-arch

A guide for writing Rust backends (axum + SeaORM) in a custom Clean Architecture:
feature modules, a pure core, and IO at the edges.

Start with [`specs/README.md`](specs/README.md).

| Topic | File |
|---|---|
| Words we use | [`specs/glossary.md`](specs/glossary.md) |
| Input, core, output | [`specs/architecture/layers.md`](specs/architecture/layers.md) |
| Root of `src/` | [`specs/architecture/layout.md`](specs/architecture/layout.md) |
| Inside a module | [`specs/architecture/module-layout.md`](specs/architecture/module-layout.md) |
| Module tiers: Basic, Standard, Rich, Bounded | [`specs/architecture/tiers.md`](specs/architecture/tiers.md) |
| Decisions | [`specs/adr/`](specs/adr/) |

Status: specs first. The example app (`health`, `project`, `todo`, `user`, `auth`) comes next.
