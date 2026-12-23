# E19 — Shared composition root + single CLI parse

- **Status**: en cours — implemented in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24), awaiting merge before `livré`.
- **Source**: [AUDIT.md](../AUDIT.md) findings #6, #21
- **Plan**: [docs/plans/e19-composition-root.md](../docs/plans/e19-composition-root.md)

## Problem

ITs re-wire services by hand, duplicating `main.rs` DI: a wiring change can break
prod without failing any IT. CLI args are parsed twice (`main.rs:131` for
`needs_admin`, then `cli::run` re-parses at `cli.rs:89`).

## Objective

- One wiring factory (`src/composition.rs`, lib root) used by `main.rs` and the ITs.
- CLI args parsed once; `cli::run` receives the parsed command.

## Scope

- `src/composition.rs` (new), `src/main.rs`, `src/lib.rs`,
  `src/presentation/cli.rs`, `tests/*.rs`.

## Out of scope

- TUI loop changes; new CLI commands; behavior changes.

## Acceptance criteria

- `main.rs` reduced to thin orchestration; no IT duplicates `build_pack_service`
  logic; `parse` called once per invocation; existing ITs green (behavior unchanged);
  gate green.
