# Plan: Shared composition root + single CLI parse (E19)

> Status: **proposed** — awaiting user go. Gate before delivery: `cargo fmt --check`,
> `cargo clippy --all-targets -- -D warnings`, `cargo test`. Source:
> [AUDIT.md](../../AUDIT.md) findings #6, #21. Master decision: D9. Fiche:
> [.evolutions/e19-composition-root.md](../../.evolutions/e19-composition-root.md).

## Goal

One wiring factory used by `main.rs` **and** the integration tests (no more
hand-duplicated DI in ITs), and CLI args parsed exactly once per invocation.

## Findings covered

- **#6** `tests/split_screen_ui.rs:16-60` — ITs re-wire services by hand, duplicating `main.rs`.
- **#21** `src/main.rs:131` vs `:142` — args parsed twice (`cli::parse` then `cli::run` re-parses at `cli.rs:89`).

## Architecture decisions

- **D1 (#6, master D9)** — new `src/composition.rs` at lib root (outermost module:
  it may import application + infrastructure + presentation; the architecture test
  only scans `src/presentation/` and `src/application/`, so this stays legal).
  Moves `load_config`, `build_app`, `ensure_user_root`, `build_admin_service`,
  `build_pack_service` from `main.rs`. `main.rs` becomes thin orchestration
  (args → config → library → CLI dispatch or TUI loop). ITs that replicate the
  `main.rs` wiring (`tests/split_screen_ui.rs`, `pack_install.rs`,
  `cli_profiles.rs`, `cli_headless.rs`, `config_cli.rs`, `pack_admin.rs`) switch to
  the factory; ITs needing custom roots keep their own adapters but reuse the
  service-construction helpers. Functions are `pub` with doc comments (integration
  tests use the public API — `pub(crate)` would not work).
- **D2 (#21)** — `cli::run` takes the parsed `Option<CliCommand>` instead of
  re-parsing `args`; `main.rs` parses once and uses the result for both
  `needs_admin` and dispatch. `cli.rs` tests updated.

## Steps

1. Extract `composition.rs` — files: `src/composition.rs` (new), `src/main.rs`,
   `src/lib.rs` — verify: `cargo check && cargo test`.
2. Migrate ITs to the factory — files: `tests/*.rs` — verify: `cargo test` (all IT).
3. Single parse — files: `src/presentation/cli.rs`, `src/main.rs` — verify:
   `cargo test --test cli_headless && cargo test`.
4. Gate — verify: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.

## Risks and mitigations

- Composition root in the lib widens the public API surface → keep functions `pub`
  only as needed, with doc comments.
- Behavior must stay identical → the existing IT suites are the safety net; any
  IT behavior change is a red flag, not an adjustment to make pass.

## Out of scope

- TUI loop changes; new CLI commands; any behavior change.

## Acceptance criteria

- `main.rs` reduced to thin orchestration; no IT duplicates `build_pack_service`
  logic; `parse` called once per invocation; all existing ITs green unchanged; full
  gate green.
