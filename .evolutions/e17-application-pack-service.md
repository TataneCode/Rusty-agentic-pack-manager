# E17 — Application: PackService cleanup + install rollback

- **Status**: en cours — rollback and UTs are in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24), but the induced-failure IT required by the acceptance criteria is deferred; E17 remains `en cours` even after merge until that IT lands.
- **Source**: [AUDIT.md](../AUDIT.md) findings #17, #19, #20, #18 (priority raised per PR #22 review)
- **Plan**: [docs/plans/e17-application-pack-service.md](../docs/plans/e17-application-pack-service.md)

## Problem

`PackService::find` exposes the domain entity `Pack` as public API (forbidden by
`rules/application.md`; one real IT caller at `tests/pack_install.rs:308`);
`PackService` is constructible in degraded states via `with_*` builders; a hardcoded
`"vibe"` fallback leaked into the application layer; and install is not
transactional — a mid-copy or index-record failure leaves partial files on disk.

## Objective

- `find` replaced by a DTO-returning `find_summary`, then deleted.
- `profiles` / `default_cli` become constructor parameters (no more `with_*` builders).
- `"vibe"` fallback replaced by a typed error.
- Install rolls back already-copied destinations on failure (UT + IT proof).

## Scope

- `src/application/pack/{service,dto}.rs`, `src/main.rs`,
  `tests/{pack_install,cli_profiles,split_screen_ui}.rs`.

## Out of scope

- Domain changes (E16); UI error display (E18).
- `PackRepository::find` port (legal: domain entity inside the application layer).

## Acceptance criteria

- No public service method returns a domain entity; no `with_*` builders; no `"vibe"`
  literal in application; induced-failure IT proves zero partial files; gate green.
- Rollback behavior change (master plan risk) confirmed with the user before step 4.
