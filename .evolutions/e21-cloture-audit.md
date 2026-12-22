# E21 — Audit closure: full gate + AUDIT.md statuses + registry

- **Status**: proposé (plan written, awaiting go)
- **Source**: master correction plan, final lot
- **Plan**: [docs/plans/e21-audit-closure.md](../docs/plans/e21-audit-closure.md)

## Problem

Once E15–E20 are delivered, the audit deliverable and the registry must reflect
reality: every finding needs a resolution status and every evolution its PR link.

## Objective

- Full quality gate on the final state.
- `AUDIT.md`: per-finding resolution status (resolved in PR #X / deferred with reason).
- `.evolutions/index.md` and fiches: E15–E20 marked livré with PR links.

## Scope

- `AUDIT.md`, `.evolutions/index.md`, `.evolutions/e15…e20.md`, `CONTEXT.md` (if the
  project-status line references the audit).

## Out of scope

- Any code change.

## Acceptance criteria

- Gate green; every AUDIT.md finding has a status; registry consistent with merged PRs.
