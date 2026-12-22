# Plan: Docs/rules realignment + scenario matrix + MSRV CI + mockall doc (E20)

> Status: **proposed** — awaiting user go. Gate before delivery: `cargo fmt --check`,
> `cargo clippy --all-targets -- -D warnings`, `cargo test`. Source:
> [AUDIT.md](../../AUDIT.md) findings #7, #8, #15, #4, #3, #23. Master decisions:
> D1, D2, D7 (user-approved). Fiche:
> [.evolutions/e20-docs-regles-ci.md](../../.evolutions/e20-docs-regles-ci.md).

## Goal

Rules and navigation maps match the real tree and the code's actual conventions;
the scenario matrix promised by `rules/testing.md` exists; the declared MSRV 1.88 is
verified in CI; `mockall`'s presence in `[dependencies]` is documented.

## Findings covered

- **#7** doc/code drift between legacy numbered layer paths and the real `src/domain/`… tree (19 files) + nonexistent `presenter.rs`.
- **#8** `rules/domain.md` rules 1-2 contradiction (user decision D2: rewrite rule 2).
- **#15** mutable pub fields forbidden by `rules/domain.md` (user decision D1: amend the rule).
- **#4** `rules/testing.md` promises a scenario matrix in `docs/` that does not exist.
- **#3** no MSRV 1.88 job in `.github/workflows/ci.yml`.
- **#23** `mockall` in `[dependencies]` undocumented (user decision D7: keep + document).

## Architecture decisions

- **D1 (#7)** — replace legacy numbered layer references with the real paths
  (`src/domain`, `src/application`, `src/infrastructure`, `src/presentation`) in the
  19 identified files: `rules/*.md`, `README.md`, `CONTEXT.md`, `AGENTS.md`,
  `docs/plans/{init,e01-lock-layer-boundaries,e02-cli-profiles}.md`,
  `.agents/skills/{layer-rules,rust-refactoring,rust-architecture-planning,rust-testing,audit,rust-code-review,rust-bugfix,rust-dependency,rust-feature-ddd}/**`.
  Also: `rules/testing.md` `presenter.rs` mention → align with
  `rules/presentation.md` (three-concern separation, no mandatory `presenter.rs`);
  `rules/presentation.md` library.rs I/O exception → **remove** (obsolete after E15);
  `rules/infrastructure.md` adapter list → add the library-discovery adapter from E15.
  Verification: `grep -rln '0[1-4]_\(domain\|application\|infrastructure\|presentation\)'`
  over the repo returns nothing. Remaining occurrences in the audit, architecture
  map and historical fiches are cleaned too, without changing their substance.
- **D2 (#8, master D2)** — `rules/domain.md` rule 2 rewritten: "Errors: manual impl
  of `Display` + `std::error::Error` (no `thiserror` in the domain — rule 1 keeps
  the domain dependency-free)".
- **D3 (#15, master D1)** — `rules/domain.md` anti-pattern "Mutable pub fields on
  entities" amended: pub fields allowed on entities whose constructors validate
  invariants; state changes go through named methods when an invariant is at stake;
  convention documented with the `Pack`/`PackItem` example.
- **D4 (#4)** — create `docs/scenario-matrix.md` mapping each IT suite
  (`architecture`, `cli_cross_compat`, `cli_headless`, `cli_profiles`, `config_cli`,
  `pack_admin`, `pack_install`, `split_screen_ui`) to the user scenarios it covers;
  link it from `rules/testing.md` (which already promises it).
- **D5 (#3)** — CI gains an MSRV job: `dtolnay/rust-toolchain@1.88` +
  `cargo check` (matches `rust-version = "1.88"` in `Cargo.toml`).
- **D6 (#23, master D7)** — `Cargo.toml` comment above `mockall` explaining why it
  is a regular dependency (`#[automock]` on non-test traits); **no**
  `cfg_attr(test)` switch (PR #22 review reserve).

## Steps

1. Doc path realignment — files: the 19 listed — verify: grep returns nothing.
2. `rules/domain.md` amendments (D2 + D3) — verify: cross-read each amended rule
   against the code before committing.
3. Rule text fixes (`presenter.rs`, library.rs exception, adapter list) — files:
   `rules/{testing,presentation,infrastructure}.md` — verify: re-read.
4. Scenario matrix — files: `docs/scenario-matrix.md` (new), `rules/testing.md` —
   verify: link resolves, suites match `tests/` directory listing.
5. MSRV CI job — files: `.github/workflows/ci.yml` — verify: YAML reviewed
   (`actionlint` if available).
6. `Cargo.toml` mockall comment — verify: `cargo clippy --all-targets -- -D warnings`.
7. Gate — verify: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.

## Risks and mitigations

- 19-file doc sweep can miss references → the grep verification is the safety net.
- Rule amendments must mirror the code exactly → cross-read against the code before
  committing; a rule that drifts again is worse than no rule.

## Out of scope

- Code changes (except the `Cargo.toml` comment and the CI workflow); renaming
  directories to match the old doc (the doc moves, not the tree).

## Acceptance criteria

- Grep for old layer paths returns nothing; `rules/domain.md` contradiction gone and
  amendments mirror the code; scenario matrix exists and is linked; CI runs an MSRV
  job; full gate green.
