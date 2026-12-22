# Plan: Application — PackService cleanup + install rollback (E17)

> Status: **proposed** — awaiting user go. Gate before delivery: `cargo fmt --check`,
> `cargo clippy --all-targets -- -D warnings`, `cargo test`. Source:
> [AUDIT.md](../../AUDIT.md) findings #17, #19, #20, #18 (priority raised per PR #22
> review). Master decisions: D8, D10. Fiche:
> [.evolutions/e17-application-pack-service.md](../../.evolutions/e17-application-pack-service.md).

## Goal

`PackService` exposes DTOs only, is constructed complete (no degraded states by
convention), carries no hardcoded `"vibe"` default, and install leaves no partial
files on disk when it fails.

## Findings covered

- **#17** `src/application/pack/service.rs:79` — public API returning the domain entity `Pack` (one real caller: `tests/pack_install.rs:308`).
- **#19** `src/application/pack/service.rs:26-58` — degraded states via `with_*` builders.
- **#20** `src/application/pack/service.rs:112` — hardcoded `"vibe"` fallback.
- **#18** `src/application/pack/service.rs:120-152` — non-transactional install (partial files on failure).

## Architecture decisions

- **D1 (#17, master D10)** — replace `PackService::find` with
  `find_summary(name) -> Result<PackSummaryDto, ApplicationError>`; adapt the one
  real caller (`tests/pack_install.rs:308`, assert on `dto.clis`); delete `find`.
  Note: the `PackRepository::find` **port** stays — returning a domain entity inside
  the application layer is legal; only the service's public UI-facing API violated
  the rule.
- **D2 (#19)** — `PackService::new(repository, destination, index,
  profiles: CliProfileService, default_cli: Option<String>)`: `profiles` required
  (`main.rs` always passes it; tests build a `CliProfileService` over mock
  repositories), `default_cli` optional config parameter; delete the
  `with_profiles`/`with_default_cli` builders. Update all constructions
  (`service.rs` tests ~20 sites, `tests/cli_profiles.rs`, `tests/pack_install.rs`,
  `tests/split_screen_ui.rs`, `src/main.rs`).
- **D3 (#20)** — `default_cli()` drops the `"vibe"` fallback:
  `pack.clis.first().ok_or(DomainError::EmptyCliList)?`. `Pack::new` guarantees a
  non-empty cli list; the error is defensive against pub-field mutation.
- **D4 (#18, master D8 — behavior change, confirm with user before implementing)** —
  `install()` tracks copied destinations; on copy failure at step k, best-effort
  removal of `copies[0..k]`; on `index.record` failure, best-effort removal of all
  copied destinations. Removal failures are surfaced in the returned error (which
  now says cleanup was incomplete) rather than silently ignored. Uninstall semantics
  unchanged.

## Steps

1. `find` → `find_summary` + caller adaptation — files:
   `src/application/pack/{service,dto}.rs`, `tests/pack_install.rs` — verify:
   `cargo test`.
2. Constructor refactor — files: `src/application/pack/service.rs`, `src/main.rs`,
   `tests/{cli_profiles,pack_install,split_screen_ui}.rs` — verify:
   `cargo test --lib && cargo test`.
3. `"vibe"` fallback removal — files: `src/application/pack/service.rs` — verify:
   `cargo test --lib`.
4. Rollback — files: `src/application/pack/service.rs` (+ co-located tests) —
   verify: `cargo test --lib` (mock expectations on `remove`) + new IT in
   `tests/pack_install.rs` asserting zero partial files after an induced failure
   (tempdir).
5. Gate — verify: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.

## Risks and mitigations

- D4 changes an assumed behavior ("after the copies, never before") → flagged in the
  master plan; **confirm with the user before implementing step 4**.
- Best-effort rollback can still leave files if removal fails → the returned error
  must say cleanup was incomplete.
- Constructor refactor touches ~25 call sites → mechanical, gate after the step.

## Out of scope

- Domain changes (E16); UI error display (E18); the `PackRepository::find` port.

## Acceptance criteria

- No public service method returns a domain entity; no `with_*` builders; no `"vibe"`
  literal in the application layer; induced-failure IT proves zero partial files;
  full gate green.
