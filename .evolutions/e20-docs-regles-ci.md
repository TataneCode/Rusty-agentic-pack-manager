# E20 — Docs/rules realignment + scenario matrix + MSRV CI + mockall doc

- **Status**: en cours — implemented in [PR #24](https://github.com/TataneCode/Rusty-agentic-pack-manager/pull/24), awaiting merge before `livré`.
- **Source**: [AUDIT.md](../AUDIT.md) findings #7, #8, #15, #4, #3, #23 + user decisions D1/D2/D7
- **Plan**: [docs/plans/e20-docs-rules-ci.md](../docs/plans/e20-docs-rules-ci.md)

## Problem

Rules and maps described legacy numbered layer paths while the real tree uses
`src/domain/`… (19 files affected); `rules/domain.md` contradicts itself
("zero external crates" vs "thiserror only") and forbids the mutable pub fields
the code actually uses; `rules/testing.md` promises a scenario matrix that does
not exist; CI never checks the declared MSRV 1.88; `mockall` sits in
`[dependencies]` without explanation.

## Objective

- Doc realigned on the real tree (grep-verified), `presenter.rs` and `library.rs`
  rule texts fixed.
- `rules/domain.md`: rule 2 rewritten (manual `Display`/`Error`), pub-field
  anti-pattern amended (user decisions D1/D2).
- `docs/scenario-matrix.md` created and linked from `rules/testing.md`.
- CI gains an MSRV 1.88 job; `Cargo.toml` documents why mockall is a regular
  dependency (no `cfg_attr(test)` switch, per review reserve).

## Scope

- `rules/*.md`, `README.md`, `CONTEXT.md`, `AGENTS.md`, `AGENT_ARCHITECTURE.md`,
  `AUDIT.md` (finding wording only), `docs/plans/{init,e01,e02}*.md`, remaining
  legacy paths in historical fiches, `.agents/skills/**`, `docs/scenario-matrix.md`
  (new), `.github/workflows/ci.yml`, `Cargo.toml` (comment only).

## Out of scope

- Code changes (except the Cargo.toml comment and the CI workflow).

## Acceptance criteria

- Grep for `0[1-4]_(domain|application|infrastructure|presentation)` returns nothing;
  `rules/domain.md` contradiction gone and amendments mirror the code exactly;
  scenario matrix exists and is linked; CI runs an MSRV job; gate green.
