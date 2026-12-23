# E18 — Presentation: error popups + router/view unit tests

- **Status**: en cours — implemented in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24) with the `cargo-llvm-cov` tool gap documented; awaiting merge before `livré`.
- **Source**: [AUDIT.md](../AUDIT.md) findings #16, #22, #5 + PR #22 review (coverage metric reserve)
- **Plan**: [docs/plans/e18-presentation-errors-ut.md](../docs/plans/e18-presentation-errors-ut.md)

## Problem

Service errors are silently swallowed in `App` (`unwrap_or_default()`,
`if let Ok(...)`) instead of surfacing as `Popup::Error` as `rules/presentation.md`
rule 5 requires — an unreadable library shows an empty list with no message.
`router.rs:202` has an `unwrap` on the UI path. `router.rs` (428 loc) and
`split_view.rs` (291 loc) have zero co-located tests, and no coverage metric backs
the gap.

## Objective

- Errors surface as popups; previous lists are kept on refresh error (never blanked).
- `router.rs:202` becomes a `let-else`.
- Co-located UT for router handlers and pure render functions; coverage measured
  before/after with `cargo-llvm-cov` (local dev tool only).

## Scope

- `src/presentation/tui/{app,router,split_view}.rs`, `tests/split_screen_ui.rs`.

## Out of scope

- Wiring factory (E19); docs (E20).

## Acceptance criteria

- No `unwrap_or_default` on service calls in `app.rs`; no `unwrap` in `router.rs`;
  router/split_view have co-located tests; new IT asserts the error popup renders;
  coverage delta recorded (or the tool gap documented); gate green.
