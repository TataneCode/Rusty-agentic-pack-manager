# E15 — Harden the architecture test + move PackLibrary discovery out of presentation

- **Status**: en cours — implemented in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24), awaiting merge before `livré`.
- **Source**: [AUDIT.md](../AUDIT.md) findings #1, #2, #14, #11 + PR #22 review
- **Plan**: [docs/plans/e15-harden-architecture-test.md](../docs/plans/e15-harden-architecture-test.md)

## Problem

The layer rules are declarative: `tests/architecture.rs` only scans `use ` lines and
greps the literal `std::fs`, so qualified paths and I/O via `Path::is_dir()` /
`std::env` bypass it. Proof: the PackLibrary discovery (env + disk I/O) lives in
`src/presentation/library.rs` today, undetected — an explicit violation of
`rules/presentation.md`.

## Objective

- Detectors that see qualified paths and real I/O entry points, proven RED on the
  current code before any fix (evidence recorded in the PR).
- PackLibrary discovery moved to `src/infrastructure/filesystem/library.rs`;
  near-duplicate root resolvers factored (#11).
- Newly detected violations fixed in the same evolution: `router.rs:229`
  (`Path::is_dir()` in the TUI) routed through the explorer port; `cli.rs:161`
  (`std::env::current_dir()`) resolved at the DI point.

## Scope

- `tests/architecture.rs`, `src/presentation/library.rs` (deleted),
  `src/infrastructure/filesystem/library.rs` (new home),
  `src/application/explorer/{traits,service}.rs`,
  `src/infrastructure/filesystem/explorer.rs`,
  `src/presentation/tui/router.rs`, `src/presentation/cli.rs`, `src/main.rs`,
  `src/lib.rs`.

## Out of scope

- Doc realignment of `rules/presentation.md` (E20) — flagged in the E15 PR.
- Any change to discovery order / override semantics.

## Acceptance criteria

- Hardened `cargo test --test architecture` green; pre-fix RED output recorded.
- No direct I/O and no `crate::domain`/`crate::infrastructure` import (qualified
  paths included) anywhere under `src/presentation/`.
- Discovery behavior unchanged (moved tests green).
