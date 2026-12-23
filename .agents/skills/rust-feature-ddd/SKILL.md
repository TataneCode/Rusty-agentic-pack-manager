---
name: rust-feature-ddd
description: Implement a new feature in this project while respecting the 4-layer DDD architecture (domain → application → infrastructure → presentation → wiring). Use whenever a task adds a behavior, a screen, an entity or a filesystem operation.
---

# Skill: DDD implementation of a Rust feature

## Project context

rusty-agentic-pack-manager is a Rust TUI (ratatui + crossterm + syntect; serde + toml manifests; **synchronous** std::fs, no tokio) to manage agentic packs.

**Strictly inward** dependency flow:

```
ui (src/presentation) → application (src/application) → domain (src/domain) ← infrastructure (src/infrastructure)
```

> Detailed per-layer rules: load `rules/domain.md`, `rules/application.md`, `rules/infrastructure.md`, `rules/presentation.md` at the repository root (shared source of truth — see also the `layer-rules` skill).

## Procedure — 5 steps

Layer order: **domain → application → infrastructure → presentation → wiring**. One step = one potential commit; the repo stays green at every step.

1. **Domain** (`src/domain/<area>/`)
2. **Application** (`src/application/<area>/`)
3. **Infrastructure** (`src/infrastructure/<area>/`)
4. **Presentation** (`src/presentation/tui/`)
5. **Wiring** (`src/composition.rs`, `src/main.rs`, `src/lib.rs`)

Detailed checklists per step: [references/layer-checklists.md](references/layer-checklists.md).

## Tests (mandatory)

- New logic → co-located UT; new user-facing behavior → IT scenario in `tests/`. See [rules/testing.md](../../../rules/testing.md) and the `rust-testing` skill.

## Verification (mandatory before delivery)

```bash
cargo fmt
cargo clippy -- -D warnings
cargo test
cargo check
```

## Forbidden anti-patterns

- Importing an external crate in `src/domain` (errors use manual `Display`/`Error`).
- Using a `toml` or raw `std::fs` type outside `infrastructure` adapters.
- Exposing a domain entity to the UI (always a DTO).
- Business logic in adapters or UI action handlers.
- A new constructor that bypasses validation (infallible `pub fn new` on a validated value object).
