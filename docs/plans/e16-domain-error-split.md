# Plan: Domain — split error.rs, root-level DomainError, renames (E16)

> Status: **proposed** — awaiting user go. Gate before delivery: `cargo fmt --check`,
> `cargo clippy --all-targets -- -D warnings`, `cargo test`. Source:
> [AUDIT.md](../../AUDIT.md) findings #9, #10, #12, #13. Master decisions: D6, D11.
> Fiche: [.evolutions/e16-domaine-error-split.md](../../.evolutions/e16-domaine-error-split.md).

## Goal

`src/domain/pack/error.rs` contains only the error enum and its `Display`/`Error`
impl; install planning lives in its own module; `DomainError` sits at the domain
root; no `plan_install` name collision between domain and application.

## Findings covered

- **#9** `src/domain/pack/error.rs:96-206` — error module mixes enum and install-plan logic.
- **#10** `src/domain/pack/error.rs:130-206` — path-validation rule implemented twice (drift risk).
- **#12** `src/domain/config/value_objects.rs:5`, `src/domain/cli_profile/profile.rs:6` — `DomainError` coupled to the pack subdomain.
- **#13** `src/domain/pack/error.rs:96` vs `src/application/pack/service.rs:165` — `plan_install` name collision.

## Architecture decisions

- **D1 (characterization first, master D6)** — before any merge of
  `normalize_in_target` / `validate_item_destination`, pin both behaviors with tests
  on a shared input matrix (`"a/./b"`, `"./"`, `"."`, `""`, `"/abs"`, `"../x"`,
  `"a/../../b"`, `"a/b"`). Record similarities/differences in the PR description.
  The contexts differ today: install resolves against `target_root` and rejects the
  reserved index filename; template rendering (`cli_profile/profile.rs:80,110`)
  validates without a root.
- **D2 (split, #9)** — new `src/domain/pack/plan.rs` holds `PlannedCopy`,
  `plan_install`, `resolve_destination`, `normalize_in_target`,
  `validate_item_destination` + their tests; `src/domain/pack/error.rs` keeps
  `DomainError` + `Display` + `impl Error` + enum tests. `src/lib.rs` updated
  (`domain::pack::plan`).
- **D3 (merge decision, master D6)** — if characterization shows identical path
  invariants, factor a shared private helper (e.g. `validate_relative_components`)
  used by both public functions, keeping both public signatures (callers unchanged);
  if the invariants differ, keep both functions and cross-reference them in doc
  comments. **No public behavior change either way.**
- **D4 (root error, master D11, #12)** — move `DomainError` to `src/domain/error.rs`;
  update all importers (`application/error.rs`, `application/*/service.rs`,
  `infrastructure/*`, `domain/*`). No re-export shim — clean imports. Verified by
  grep: no `domain::pack::error::DomainError` left.
- **D5 (rename, #13)** — domain `plan_install` → `plan_copies` (the application
  dry-run keeps its `plan_install`). Files: `domain/pack/plan.rs`,
  `application/pack/service.rs:14,229`, `tests/cli_profiles.rs:21,210`.

## Steps

1. Characterization tests — files: `src/domain/pack/error.rs` (test module) —
   verify: `cargo test --lib` (green; pins current behavior).
2. Split + rename — files: `src/domain/pack/{error,plan}.rs`, `src/lib.rs`,
   `src/application/pack/service.rs`, `src/domain/cli_profile/profile.rs`,
   `tests/cli_profiles.rs` — verify: `cargo test --lib && cargo test`.
3. Merge-or-document decision (D3) — files: `src/domain/pack/plan.rs` — verify:
   `cargo test --lib` (behavior unchanged).
4. `DomainError` to the domain root — files: `src/domain/error.rs` (new),
   `src/lib.rs`, all importers — verify: grep clean + `cargo check && cargo test`.
5. Gate — verify: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.

## Risks and mitigations

- Mechanical import refactor across all layers → one dedicated step, gate after each.
- Merge changing validation behavior → characterization tests guard it; public
  signatures unchanged (D3).
- Missed importer → grep verification (`domain::pack::error`) is the safety net.

## Out of scope

- Pub-field rule amendment (E20); application-layer refactors (E17); any public
  behavior change of path validation.

## Acceptance criteria

- `error.rs` = enum + `Display` only; no `plan_install` symbol in the domain;
  `DomainError` imported from `crate::domain::error` everywhere (grep-verified);
  validation behavior unchanged (characterization tests green); full gate green.
