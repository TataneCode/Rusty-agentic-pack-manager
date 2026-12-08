---
name: fullstack-frontend
description: "Implement the frontend part of an approved plan from plans/: modular architecture under the front rules, consuming the backend contract, quality gate green, then hand off to the review stage. Use for stage 3 of the harness pipeline or for any frontend-only change under the harness."
user-invocable: true
license: MIT
---

# Full-stack frontend

Stage 3 of the harness. Implements the frontend tasks of the approved plan saved in `plans/`, consuming the backend contract as handed off by the backend stage. Delegate to the frontend dev agent (`fullstack-frontend-dev`) when the environment has sub-agents; otherwise execute directly, following the same rules.

## Inputs

- The approved plan file in `plans/` + the backend stage report (contract facts, names, decisions).
- `fullstack.toml`: frontend language, glossary, extra rules, gate commands.
- The harness rules, already loaded as context — they govern this stage; this skill never restates them: `fullstack-front` (architecture + principles + readability), `fullstack-testing`, `fullstack-quality`.

## Procedure

1. **Load the plan file** from `plans/`; re-read its frontend tasks and the handed-off contract. Same names, same field names — the frontend does not rename the backend's terms (rule `fullstack-glossary`).
2. **Read the target modules entirely** before modifying them; check the existing design-system/house components to reuse before creating anything.
3. **Load the framework rule pinned in `fullstack.toml`** — read `frontend_framework_rule`; if it names a framework skill (`fullstack-angular`, `fullstack-react`, `fullstack-vue`), load that skill and apply it for the whole stage. Unpinned → no framework rule is loaded; say so in one line.
4. **Implement under rule `fullstack-front`** and the pinned framework rule: the change lands in the planned feature module; components presentational, state layered, API access at the module level.
5. **Readability discipline (rule `fullstack-front`)**: humanly readable code over factorization — no premature extraction, no forwarding wrapper.
6. **Tests alongside (rule `fullstack-testing`)**: the planned behavior tests (render, interaction, accessible output), no internal state snapshots.
7. **Run the gate (rule `fullstack-quality` and the pinned framework rule's commands)**: format → lint → tests, all green. Red gate = the stage is not done.
8. **Report** with the stage report format: done, gate, skipped/risks, and the points the review should dig into.

## Rules

- The boundaries of rule `fullstack-front` are never cut: accessibility, input validation, error and loading states.
- The plan is the contract: name skipped ideas in one line, do not build them.
- Keep the diff minimal; match the module's existing conventions.
- A contract mismatch discovered here (field missing, shape different) is reported and the plan file updated — not worked around with a silent mapping layer.
