# Audit: test harness, structure, design

Scope: whole repo (`src/`, `tests/`, `rules/`, `docs/`, CI). Read-only audit, judged against the repo's own rules (`AGENTS.md`, `CONTEXT.md`, `rules/`), not personal preferences. Audited commit: `873c0a2` (main).

Checks run (observations, no fixes): `cargo fmt --check` OK; `cargo clippy --all-targets -- -D warnings` OK; `cargo test` OK — 244 tests (174 co-located UT + 70 IT), 0 failed, 0 ignored.

## Summary

Healthy overall: quality gate green, strictly-inward dependency flow respected in `src/`, pure domain, real and well-named test coverage. The main debt is *around* the code: (1) explicit layer-rule violations that the harness meant to lock them cannot detect, (2) rules documentation drifted from the real tree, (3) errors silently swallowed in the UI. Four explicit rule violations found; they call for planned refactors, not patches.

## Findings

### Test harness & CI

| # | Severity | Location | Finding | Suggestion |
|---|---|---|---|---|
| 1 | 🔴 | `tests/architecture.rs:38-56` | Architecture test only scans lines starting with `use `: a fully-qualified path (`crate::domain::…` inline) bypasses the rule undetected. | Extend detection to qualified paths anywhere in the source (outside comments). |
| 2 | 🔴 | `tests/architecture.rs:87-95` | The "no direct I/O in presentation" rule only greps the literal `std::fs`: `Path::is_dir()`, `std::env::current_exe()` or `fs::` after import evade it. Proof: violation #14 exists today undetected. | Detect I/O entry points (`is_dir`, `read_dir`, `env::`, `File`, `fs::` after import), or complement with a per-layer dependency review. |
| 3 | 🟡 | `.github/workflows/ci.yml` | No job checks the declared MSRV 1.88: CI runs stable only and would not catch accidental use of newer APIs. | Add a `cargo +1.88 check` job. |
| 4 | 🟡 | `rules/testing.md` vs `docs/` | `rules/testing.md` points to a "scenario matrix" in `docs/` that does not exist. | Create the matrix (or fix the rule if abandoned). |
| 5 | 🟡 | `src/presentation/tui/router.rs` (428 loc), `split_view.rs` (291 loc) | Zero co-located tests on the router (all action logic) and the pure render functions, though `rules/testing.md` requires UT for presenter logic and pure view functions; covered only indirectly by IT. | Add co-located UT; measure coverage before/after with `cargo-llvm-cov` (plan D12). |
| 6 | 🟢 | `tests/split_screen_ui.rs:16-60` | ITs rewire services by hand (duplicating `main.rs` wiring): a DI change in `main.rs` can break prod without failing IT. | Extract a shared wiring factory used by ITs and the binary (plan D9). |

### Structure

| # | Severity | Location | Finding | Suggestion |
|---|---|---|---|---|
| 7 | 🟡 | `rules/README.md`, `rules/domain.md`, `CONTEXT.md` vs `src/` | Doc/code drift: rules and map described legacy numbered layer directories while the real tree uses `src/domain/`, `src/application/`, `src/infrastructure/` and `src/presentation/` (19 files affected, incl. `.agents/skills/`). `rules/testing.md` also mentioned a nonexistent `presenter.rs`. | Realign docs on the real tree. |
| 8 | 🟡 | `rules/domain.md` rules 1-2 | Internal contradiction: "zero external crates" vs "thiserror only". The code implements `Display`/`Error` manually. | Decision (plan D2): rewrite rule 2 to describe the manual impl already in place. |
| 9 | 🟡 | `src/domain/pack/error.rs:96-206` | `error.rs` (206 non-test loc) mixes the error enum with install-plan business logic (`plan_install`, `PlannedCopy`, `normalize_in_target`, `validate_item_destination`). | Split: `error.rs` (enum + Display) and a dedicated install-plan module. |
| 10 | 🟡 | `src/domain/pack/error.rs:130-206` | `normalize_in_target` (install) and `validate_item_destination` (creation / template rendering) implement the same path rule twice — drift risk. | Decision (plan D6): characterization tests first; merge only if the invariants are identical, else document the distinction. |
| 11 | 🟡 | `src/presentation/library.rs:133-185` | `resolve_roots` and `resolve_profile_roots` are near-identical (same algorithm on `packs/` then `clis/`). | Factor into one generic function (with #14). |
| 12 | 🟢 | `src/domain/config/value_objects.rs:5`, `src/domain/cli_profile/profile.rs:6` | `DomainError` is defined in `domain::pack::error` and imported by the `config` and `cli_profile` subdomains: cross-subdomain coupling. | Move the shared error enum to the `domain` root (plan D11). |
| 13 | 🟢 | `src/domain/pack/error.rs:96` vs `src/application/pack/service.rs:165` | Name collision: `plan_install` means the domain copy plan and the application dry-run — two semantics, one name. | Rename one (e.g. domain `plan_copies`). |

### Design

| # | Severity | Location | Finding | Suggestion |
|---|---|---|---|---|
| 14 | 🔴 | `src/presentation/library.rs:48-185` | Pack library discovery (env vars, `current_exe`, `current_dir`, on-disk `is_dir()` checks at :154,180) lives in the presentation layer and performs I/O outside `#[cfg(test)]`, explicitly forbidden by `rules/presentation.md`. | Move `PackLibrary` discovery to infrastructure (plan D4); presentation receives resolved roots only. |
| 15 | 🔴 | `src/domain/pack/entity.rs:11-14,42-46`, `installed.rs:16-19` | `Pack`, `PackItem`, `InstalledPack` expose all fields as mutable `pub`, mutated directly in tests; `rules/domain.md` forbids it. | Decision (plan D1): amend `rules/domain.md` to allow mutable pub fields (validating constructors + documented convention). |
| 16 | 🔴 | `src/presentation/tui/app.rs:108-122,152,168-169` | Service errors are silently swallowed (`list().unwrap_or_default()`, `if let Ok(...)`); `rules/presentation.md` rule 5 requires "catch ApplicationError → popup message". An unreadable library shows an empty list with no message. | Surface errors in the app `popup` instead of converting them to empty lists. |
| 17 | 🟡 | `src/application/pack/service.rs:79` | `PackService::find` returns the domain entity `Pack` as public API, forbidden by `rules/application.md` (always a DTO). Corrected during planning: one real caller exists, `tests/pack_install.rs:308`. | Replace with a DTO (e.g. `find_summary`), adapt the IT, then remove (plan D10). |
| 18 | 🟡 | `src/application/pack/service.rs:120-152` | Install is not transactional: copies then index record; a mid-copy or `index.record` failure leaves partial files with no cleanup. | Decision (plan D8, priority raised per PR review): rollback already-copied destinations on failure + UT/IT. |
| 19 | 🟡 | `src/application/pack/service.rs:26-58` | `PackService` is constructible in degraded states by convention (`profiles: Option`, `default_cli: Option` via `with_*` builders). | Make them constructor parameters (plan lot 3). |
| 20 | 🟢 | `src/application/pack/service.rs:112` | Hardcoded `"vibe"` fallback in the application layer: a config decision leaked into the service. | Replace with a typed error (plan lot 3). |
| 21 | 🟢 | `src/main.rs:131` vs `:142` | Args parsed twice: `cli::parse` for `needs_admin`, then `cli::run` re-parses (`cli.rs:89`). | Parse once, pass the parsed command (plan D9). |
| 22 | 🟢 | `src/presentation/tui/router.rs:202` | `self.confirm.take().unwrap()`: logically safe (guarded by `let-else`) but an `unwrap` on the UI path. | Replace with `let Some(...) else { return };`. |
| 23 | 🟢 | `Cargo.toml` | `mockall` in `[dependencies]` (required by `#[automock]` on non-test traits): compiled into the release binary. | Decision (plan D7, per PR review): keep and document why in `Cargo.toml`; no `cfg_attr(test)` switch. |

## Resolution status (E21)

Status at this documentation update: **22 resolved, 1 partially resolved (#18)**.
[PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) is still **open**: “resolved” below means implemented and
verified on its branch, not merged delivery. Registry entries therefore remain
`en cours`; the footer records the post-merge actions.

| # | Resolution and evidence |
|---|---|
| 1 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E15: qualified-path detection added and proven RED before the fix. |
| 2 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E15: filesystem/environment I/O entry points are detected, including in test modules. |
| 3 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E20: MSRV 1.88 job added; local and CI `cargo check` are green. |
| 4 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E20: `docs/scenario-matrix.md` created and linked; it covers all 8 IT suites. |
| 5 | Resolved with documented tool gap in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E18: router/split_view UTs added; `cargo-llvm-cov` was unavailable, so no coverage metric is claimed (allowed by plan D12). |
| 6 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E19: the shared composition root is used by the binary and the ITs. |
| 7 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E20: real layer paths restored; repo-wide legacy-path grep is empty; presenter/library rule texts aligned. |
| 8 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E20: the domain rule now matches the manual `Display`/`Error` implementations; the `thiserror` contradiction is gone. |
| 9 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E16: the error enum was split from install planning into `domain/error.rs` and `domain/pack/plan.rs`. |
| 10 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E16: characterization proved the invariants differ; both functions were retained and the distinction documented, as approved. |
| 11 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E15: root resolvers factored during the PackLibrary move. |
| 12 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E16: `DomainError` moved to the domain root and all importers were updated. |
| 13 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E16: domain `plan_install` renamed `plan_copies`; the application dry-run name is unchanged. |
| 14 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E15: PackLibrary discovery moved to infrastructure and presentation I/O was removed. |
| 15 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E20: mutable `pub` entity fields are allowed by the amended rule, with validating constructors and named methods for invariant-sensitive changes. |
| 16 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E18: startup/refresh errors surface as `Popup::Error`; previous lists are kept on refresh failure; IT added. |
| 17 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E17: `find_summary` returns `PackSummaryDto`; the entity-returning `find` was removed. |
| 18 | **Partially resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E17.** Rollback and UTs are implemented and green. **Deferred:** the induced-failure IT proving zero partial files, required by the E17 acceptance criteria, is still missing; E17 cannot be marked `livré` until that follow-up lands. |
| 19 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E17: `profiles`/`default_cli` are required constructor inputs; `with_*` builders were removed. |
| 20 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E17: the hardcoded `"vibe"` fallback was replaced by typed `DomainError::EmptyCliList`. |
| 21 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E19: CLI args are parsed once and the parsed command is passed to `cli::run`. |
| 22 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E18: `confirm.take().unwrap()` was replaced by let-else; router UTs were added. |
| 23 | Resolved in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) — E20: `mockall` remains a regular dependency and is documented; no `cfg_attr(test)` switch. |

## Good practices observed

- Quality gate green and actually run: fmt, strict clippy (tests included), 244 tests; CI adds cross-platform builds and RPM/DEB package smoke tests.
- Strictly-inward dependency flow respected in `src/` (grep-verified): no `domain`/`infrastructure` import from `presentation`, no `infrastructure` import from `application`, domain free of `serde`/`toml`/I/O.
- Pure, deterministic domain: validating constructors, invariants in types, typed errors without `String`/`anyhow`.
- Meaningful path protections: absolute/escaping destinations rejected, collision detection before any write, reserved index filename — the plan is computed before the first write.
- Careful test harness: behavior-named tests, infra on `tempfile::TempDir` (never system paths), `tests/architecture.rs` itself unit-tested, ITs driving the real `App` via `TestBackend`.
- Clean ports & adapters: `automock` traits in application, `Fs*` adapters confined to infrastructure, DTOs throughout the UI, `anyhow` reserved for `main.rs`.
- Exemplary navigation docs: `CONTEXT.md` "what to read / what not to read" map, ADRs and per-evolution plans (E01–E13).

## Improvement tracks — ranked by importance

1. 🔴 Harden `tests/architecture.rs` (#1, #2), then move `PackLibrary` discovery to infrastructure (#14, #11) — plan lot 1.
2. 🔴 Surface UI errors as popups (#16) — lot 4.
3. 🔴 Settle the domain pub-fields rule (#15 — decision D1: amend) — lot 6.
4. 🟡 MSRV 1.88 job in CI (#3) — lot 6.
5. 🟡 Realign rules docs with the real tree (#7, #8, #4) — lot 6.
6. 🟡 Split `domain/pack/error.rs`, settle the path-validation duplication (#9, #10, #12, #13) — lot 2.
7. 🟡 UT for router/pure views + shared IT wiring (#5, #6) — lots 4-5.
8. 🟡 Install rollback + `PackService::find` (#18, #17, #19, #20) — lot 3.
9. 🟢 Cleanup batch (#21, #22, #23) — lots 5-6.

## Review notes (PR #22)

The repo owner verified a representative sample of findings against the code: all exact, no wrong location. Six reserves, all addressed in the correction plan: unrealistic #23 suggestion → D7 (keep + document); #18 under-rated → D8 (priority raised); #10 too quick → D6 (characterization tests first); no coverage metric for #5 → D12 (llvm-cov); French deliverable in an English-doc repo → D3 (this translation); table/tracks redundancy → this deduplicated version.

---

*Read-only audit on `873c0a2`. Lots 1–7 are implemented on [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) (open at E21): 22 findings resolved and #18 partially resolved. The #5 coverage-tool gap is documented as allowed by plan D12. After the PR merges, a registry-finalization pass is required: E15, E16, E18, E19, E20 and E21 can then be marked `livré`; E17 additionally requires the deferred induced-failure rollback IT before it can be marked `livré`.*
