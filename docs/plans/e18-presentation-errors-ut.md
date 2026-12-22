# Plan: Presentation — error popups + router/view unit tests (E18)

> Status: **proposed** — awaiting user go. Gate before delivery: `cargo fmt --check`,
> `cargo clippy --all-targets -- -D warnings`, `cargo test`. Source:
> [AUDIT.md](../../AUDIT.md) findings #16, #22, #5 + PR #22 review (coverage-metric
> reserve). Master decision: D12. Fiche:
> [.evolutions/e18-presentation-erreurs-ut.md](../../.evolutions/e18-presentation-erreurs-ut.md).

## Goal

Service errors surface as `Popup::Error` instead of silent empty lists (rule
`rules/presentation.md` #5); no `unwrap` on the UI path; the router and the pure
render functions have co-located UT with a measured coverage delta.

## Findings covered

- **#16** `src/presentation/tui/app.rs:108-122,152,168-169` — errors swallowed via `unwrap_or_default()` / `if let Ok(...)`.
- **#22** `src/presentation/tui/router.rs:202` — `self.confirm.take().unwrap()` on the UI path.
- **#5** `router.rs` (428 loc) / `split_view.rs` (291 loc) — zero co-located tests, no coverage metric.

## Architecture decisions

- **D1 (#16)** — `App::new` collects errors from `list()` / `installed_in()` /
  `explorer.list()` and sets `popup = Some(Popup::Error(...))` before returning
  (`App::new` keeps returning `App`, not `Result` — the popup is the error channel
  per `rules/presentation.md` rule 5; `Popup::Error` exists at `app.rs:48`).
  `refresh_dir` / `refresh_installed`: on error, `show_error` (`app.rs:278`) and
  **keep the previous lists** (never blank them on error; the popup text says the
  refresh failed). New IT: unreadable pack root → error popup rendered (TestBackend
  buffer assertion).
- **D2 (#22)** — `router.rs:202` becomes
  `let Some(dialog) = self.confirm.take() else { return; };`.
- **D3 (#5, master D12)** — co-located UT in `router.rs` (confirm-dialog key
  handling, delete/uninstall dispatch with mock-backed services, following the
  existing `app.rs` test pattern) and in `split_view.rs` (pure render functions via
  TestBackend buffer assertions). Coverage measured before/after with
  `cargo-llvm-cov` — local dev tool only, **not** a crate dependency and **not** a
  CI step; if unavailable in the execution sandbox, record the gap explicitly in
  the PR instead of estimating.

## Steps

1. Error popups — files: `src/presentation/tui/app.rs`, `tests/split_screen_ui.rs` —
   verify: `cargo test --test split_screen_ui` + the new IT.
2. `let-else` — files: `src/presentation/tui/router.rs` — verify:
   `cargo clippy --all-targets -- -D warnings`.
3. Router UT — files: `src/presentation/tui/router.rs` — verify: `cargo test --lib`.
4. `split_view` UT + coverage measurement — files:
   `src/presentation/tui/split_view.rs` — verify: `cargo test --lib` +
   `cargo llvm-cov` (optional tool).
5. Gate — verify: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.

## Risks and mitigations

- Startup error popup changes first-render UX → asserted in the new IT.
- Keeping previous lists on refresh error can show stale data → the popup text
  states the refresh failed.
- `cargo-llvm-cov` availability → optional tool; the gap is documented, never guessed.

## Out of scope

- Wiring factory (E19); docs (E20); behavior changes beyond error surfacing.

## Acceptance criteria

- No `unwrap_or_default` on service calls in `app.rs`; no `unwrap` in `router.rs`;
  `router.rs` and `split_view.rs` have co-located tests; the new IT asserts the
  error popup renders; coverage delta recorded (or tool gap documented); full gate green.
