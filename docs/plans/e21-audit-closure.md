# Plan: Audit closure — full gate + AUDIT.md statuses + registry (E21)

> Status: **in progress** — prudent documentary closure (option A) approved by the
> user. Gate before delivery: `cargo fmt --check`,
> `cargo clippy --all-targets -- -D warnings`, `cargo test`. Source: master
> correction plan, final lot. Fiche:
> [.evolutions/e21-cloture-audit.md](../../.evolutions/e21-cloture-audit.md).

## Goal

Close the correction plan: full quality gate on the final state, every AUDIT.md
finding carrying a resolution status, and the evolutions registry consistent with
the actual PR state.

## Steps

1. Full gate on the final state — verify:
   `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.
2. `AUDIT.md` statuses — files: `AUDIT.md` — add a status per finding (resolved in
   PR #X / deferred with reason); update the footer with the open-PR state and
   the post-merge actions (option A: no delivery claim before merge).
3. Registry update — files: `.evolutions/index.md`, `.evolutions/e15…e21.md` —
   E15–E21 marked `en cours` with the PR #24 link while that PR is open; fiches'
   status lines updated. Post-merge finalization is recorded; E17 additionally
   remains `en cours` until the deferred induced-failure rollback IT lands
   (user-approved option A).
4. Project status — files: `CONTEXT.md` (only if its status line references the
   audit or the corrected findings) — verify: re-read the section.

## Risks and mitigations

- Status claims without evidence → each "resolved" status cites the PR that resolved
  it; a finding fixed outside its planned evolution is marked with the actual PR.

## Out of scope

- Any code change; new findings (they would start a new evolution, never renumber).

## Acceptance criteria

- Gate green; every AUDIT.md finding has a status backed by a PR link or an explicit
  deferral reason; registry consistent with the actual PR state (`en cours` while
  PR #24 is open and `livré` only after merge; E17 additionally remains `en cours`
  until its deferred IT lands).
