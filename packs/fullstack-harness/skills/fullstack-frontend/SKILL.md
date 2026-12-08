---
name: fullstack-frontend
description: "Implement the frontend part of an approved full-stack plan: modular architecture under the front rules, consuming the backend contract, quality gate green, then hand off to the review stage. Use for stage 3 of the harness pipeline or for any frontend-only change under the harness."
user-invocable: true
license: MIT
---

# Full-stack frontend

Stage 3 of the harness. Implements the frontend section of the approved plan, consuming the backend contract as handed off by the backend stage. Delegate to the frontend dev agent (`fullstack-frontend-dev`) when the environment has sub-agents; otherwise execute directly, following the same rules.

## Inputs

- The approved plan + the backend stage report (contract facts, names, decisions).
- `fullstack.toml`: frontend language, glossary, extra rules, gate commands.
- Rules: `fullstack-front.md` (architecture + principles), `fullstack-testing.md`, `fullstack-quality.md`.

## Procedure

1. **Re-read the plan's frontend section and the handed-off contract.** Same names, same field names — the frontend does not rename the backend's terms (see `fullstack-glossary.md`).
2. **Read the target modules entirely** before modifying them; check the existing design-system/house components to reuse before creating anything.
3. **Implement modular** (`fullstack-front.md`): the change lands in the planned feature module; components presentational, state layered, API access at the module level.
4. **Tests alongside** (`fullstack-testing.md`): the planned behavior tests (render, interaction, accessible output), no internal state snapshots.
5. **Anti-surfactorization discipline** — the code stays humanly readable:
   - Two similar components stay duplicated until the shape is stable (rule of three at most).
   - No wrapper/HOC/generic that only forwards props; no speculative props or options.
   - Markup/state stays in the form the framework makes natural; no indirection a reader must trace.
6. **Run the gate** (`fullstack-quality.md`): format → lint → tests, all green. Red gate = the stage is not done.
7. **Report** with the stage report format: done, gate, skipped/risks, and the points the review should dig into.

## Rules

- Accessibility, input validation, error and loading states are never cut (`fullstack-front.md` boundaries).
- The plan is the contract: name skipped ideas in one line, do not build them.
- Keep the diff minimal; match the module's existing conventions.
- A contract mismatch discovered here (field missing, shape different) is reported to the user — not worked around with a silent mapping layer.
