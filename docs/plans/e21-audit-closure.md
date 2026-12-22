# Plan: Audit closure — full gate + AUDIT.md statuses + registry (E21)

> Status: **proposed** — awaiting user go. Gate before delivery: `cargo fmt --check`,
> `cargo clippy --all-targets -- -D warnings`, `cargo test`. Source: master
> correction plan, final lot. Fiche:
> [.evolutions/e21-cloture-audit.md](../../.evolutions/e21-cloture-audit.md).

## Goal

Close the correction plan: full quality gate on the final state, every AUDIT.md
finding carrying a resolution status, and the evolutions registry consistent with
the merged PRs.

## Steps

1. Full gate on the final state — verify:
   `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.
2. `AUDIT.md` statuses — files: `AUDIT.md` — add a status per finding (resolved in
   PR #X / deferred with reason); update the footer (lots 1–7 delivered).
3. Registry update — files: `.evolutions/index.md`, `.evolutions/e15…e20.md` —
   E15–E20 marked `livré` with their PR links; fiches' status lines updated.
4. Project status — files: `CONTEXT.md` (only if its status line references the
   audit or the corrected findings) — verify: re-read the section.

## Risks and mitigations

- Status claims without evidence → each "resolved" status cites the PR that resolved
  it; a finding fixed outside its planned evolution is marked with the actual PR.

## Out of scope

- Any code change; new findings (they would start a new evolution, never renumber).

## Acceptance criteria

- Gate green; every AUDIT.md finding has a status backed by a PR link or an explicit
  deferral reason; registry consistent with merged PRs.
