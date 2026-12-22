# Plan: Harden the architecture test + move PackLibrary discovery out of presentation (E15)

> Status: **proposed** — awaiting user go (realization plan by plan). Gate before
> delivery: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
> `cargo test`. Source: [AUDIT.md](../../AUDIT.md) findings #1, #2, #14, #11 + PR #22
> review. Master correction-plan decisions: D4, D5. Fiche:
> [.evolutions/e15-architecture-garde-fou.md](../../.evolutions/e15-architecture-garde-fou.md).

## Goal

Make the layer rules enforceable (detectors that see qualified paths and real I/O
entry points), prove the hardened test catches today's violations, then move
pack-library discovery to infrastructure so the test goes green without ever being
weakened.

## Findings covered

- **#1** `tests/architecture.rs:38-56` — only `use ` lines scanned; qualified paths bypass.
- **#2** `tests/architecture.rs:87-95` — I/O rule greps literal `std::fs` only; #14 exists undetected.
- **#14** `src/presentation/library.rs:48-185` — env + disk I/O in presentation, forbidden by `rules/presentation.md`.
- **#11** `src/presentation/library.rs:133-185` — `resolve_roots` / `resolve_profile_roots` near-duplicates.

## Architecture decisions

- **D1 (detectors, master D5)** — imports: flag `crate::domain` /
  `crate::infrastructure` anywhere in a code line under `src/presentation/`
  (line comments stripped), not only `use` lines; the application rule
  (`crate::infrastructure` under `src/application/`) gets the same treatment. I/O:
  flag entry points `std::fs`, `fs::` (after `use std::fs`), `.is_dir()`,
  `.is_file()`, `read_dir`, `File::`, `std::env::`, `env::var`, `current_exe`,
  `current_dir(`, `metadata(`, `read_to_string`, `create_dir`. Scope: **all of
  `src/presentation/` uniformly** — this replaces the library.rs-specific test and
  its test-module exception. `src/main.rs` is outside the scanned root: env access
  at the DI point stays legal.
- **D2 (proof first, master D5)** — run the hardened test BEFORE any fix; the
  expected RED output (library.rs, router.rs:229, cli.rs:161) is recorded in the PR
  description as evidence, then the fixes turn it green. Never weaken a detector to
  make it pass: a hit is a finding to fix or an explicitly documented exception.
- **D3 (PackLibrary home, master D4)** — move the struct, `discover`/`discover_with`,
  helpers and `SYSTEM_*` consts to `src/infrastructure/filesystem/library.rs` next
  to `FsLibraryInitializer`; delete `src/presentation/library.rs`; factor
  `resolve_roots`/`resolve_profile_roots` into one generic resolver parameterized by
  subdirectory (#11). `main.rs` imports `PackLibrary` from infrastructure.
  Discovery order and override semantics unchanged.
- **D4 (newly detected violations, fixed in this evolution)** —
  - `router.rs:229` `next.is_dir()` → new port method
    `ExplorerRepository::is_dir(path) -> Result<bool, ApplicationError>` +
    `ExplorerService::is_dir` + `FsExplorer` impl; the router calls the service.
    UT with `MockExplorerRepository` + tempdir infra test.
  - `cli.rs:161` `resolve_dest` falls back to `std::env::current_dir()` → the
    default dest is resolved by the caller (`main.rs`, DI point) and passed in;
    `cli.rs` stays pure. `cli.rs` tests updated.
- **D5 (tests)** — co-located tests move with the code (library tests use
  `tempfile`, already a dev-dependency); detector unit tests extended in
  `tests/architecture.rs` `mod unit` (comment stripping, qualified paths, I/O
  entry points, false-positive cases).

## Steps

1. Harden detectors + unit tests — files: `tests/architecture.rs` — verify:
   `cargo test --test architecture` → **EXPECTED RED** on
   `src/presentation/library.rs` (:78-80, :124, :131, :154, :180),
   `src/presentation/tui/router.rs:229`, `src/presentation/cli.rs:161`; paste the
   output in the PR description.
2. Add the `is_dir` port — files: `src/application/explorer/{traits,service}.rs`,
   `src/infrastructure/filesystem/explorer.rs`, `src/presentation/tui/router.rs` —
   verify: `cargo test --lib` + `cargo test --test architecture` (router hit gone).
3. Resolve the CLI default dest at the DI point — files: `src/presentation/cli.rs`,
   `src/main.rs` — verify: `cargo test --test cli_headless` + architecture test
   (cli.rs hit gone).
4. Move PackLibrary to infrastructure + factor the root resolvers — files:
   `src/infrastructure/filesystem/library.rs` (new), `src/presentation/library.rs`
   (deleted), `src/lib.rs`, `src/main.rs` — verify: `cargo test --test architecture`
   **GREEN** + `cargo test` green.
5. Gate — verify: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.

## Risks and mitigations

- Detector false positives (comments, DTO field names like `is_dir`) → strip `//`
  comments before matching; inspect every hit; never weaken the detector.
- The explorer port addition changes a `mockall` trait → all `MockExplorerRepository`
  usages recompile; mechanical.
- `rules/presentation.md` still mentions the library.rs exception after the move →
  doc fix deferred to E20; flagged in the E15 PR description so the rule text is not
  left misleading.

## Out of scope

- Doc realignment (E20); any change to discovery order or override semantics.

## Acceptance criteria

- Hardened `cargo test --test architecture` green; pre-fix RED output recorded in the PR.
- No direct I/O and no `crate::domain`/`crate::infrastructure` import (qualified paths
  included) anywhere under `src/presentation/`.
- PackLibrary discovery lives in `src/infrastructure/filesystem/library.rs`;
  discovery behavior unchanged (moved tests green); full gate green.
