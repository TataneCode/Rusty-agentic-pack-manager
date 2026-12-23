# E16 — Domain: split error.rs, root-level DomainError, renames

- **Status**: en cours — implemented in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24), awaiting merge before `livré`.
- **Source**: [AUDIT.md](../AUDIT.md) findings #9, #10, #12, #13
- **Plan**: [docs/plans/e16-domain-error-split.md](../docs/plans/e16-domain-error-split.md)

## Problem

`src/domain/pack/error.rs` (206 non-test loc) mixes the error enum with install-plan
business logic; `DomainError` is defined in `domain::pack::error` but imported by the
`config` and `cli_profile` subdomains (cross-subdomain coupling); the domain
`plan_install` collides by name with the application dry-run `plan_install`; and the
path-validation rule is implemented twice (`normalize_in_target` /
`validate_item_destination`) with an untested drift risk.

## Objective

- Characterization tests pin both validation behaviors before any merge decision.
- `error.rs` keeps only the enum + `Display`/`Error` impl; install planning moves to
  `src/domain/pack/plan.rs`.
- `DomainError` moves to `src/domain/error.rs` (domain root).
- Domain `plan_install` renamed `plan_copies`.

## Scope

- `src/domain/pack/{error,plan}.rs`, `src/domain/error.rs` (new), `src/lib.rs`,
  `src/application/pack/service.rs`, `src/domain/cli_profile/profile.rs`,
  `tests/cli_profiles.rs`, all `DomainError` importers.

## Out of scope

- Pub-field rule amendment (E20); application-layer refactors (E17).
- Any public behavior change of path validation.

## Acceptance criteria

- `error.rs` = enum + Display only; no `plan_install` symbol in the domain;
  `DomainError` imported from `crate::domain::error` everywhere (grep-verified);
  validation behavior unchanged (characterization tests green); gate green.
