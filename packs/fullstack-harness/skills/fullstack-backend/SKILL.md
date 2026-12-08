---
name: fullstack-backend
description: "Implement the backend part of an approved plan from plans/: domain-centric code under the back rules, quality gate green, then hand off to the frontend stage. Use for stage 2 of the harness pipeline or for any backend-only change under the harness."
user-invocable: true
license: MIT
---

# Full-stack backend

Stage 2 of the harness. Implements the backend tasks of the approved plan saved in `plans/`. Delegate the implementation to the backend dev agent (`fullstack-backend-dev`) when the environment has sub-agents; otherwise execute directly, following the same rules.

## Inputs

- The approved plan file in `plans/` (`Status: approved`) — or the previous stage report when resuming.
- `fullstack.toml`: backend language, glossary, extra rules, gate commands.
- The harness rules, already loaded as context — they govern this stage; this skill never restates them: `fullstack-back` (architecture + principles + readability), `fullstack-testing`, `fullstack-quality`.

## Procedure

1. **Load the plan file** from `plans/`; re-read its backend tasks and the back/front contract. The contract is fixed: implement it exactly; if it cannot be implemented as planned, stop, update the plan file with the deviation, and say why before coding.
2. **Read the target modules entirely** before modifying them; list the places your change must reach (callers, tests, fixtures, config, migrations).
3. **Load the framework rule pinned in `fullstack.toml`** — read `backend_framework_rule`; if it names a framework skill (`fullstack-dotnet`, `fullstack-nest`, `fullstack-rust`, `fullstack-python`), load that skill and apply it for the whole stage. Unpinned → no framework rule is loaded; say so in one line.
4. **Implement under rule `fullstack-back`** and the pinned framework rule: domain-first, strictly inward dependencies, the language's idioms, YAGNI/KISS/SOLID with judgment.
5. **Readability discipline (rule `fullstack-back`)**: humanly readable code over factorization — no premature abstraction, no helper that only shortens.
6. **Tests alongside (rule `fullstack-testing`)**: the planned unit tests, the contract integration test. A bugfix starts with its failing regression test.
7. **Run the gate (rule `fullstack-quality` and the pinned framework rule's commands)**: format → lint → tests, all green. Red gate = the stage is not done.
8. **Report** with the stage report format (see `fullstack-harness`): done, gate, skipped/risks, and the contract facts the frontend stage needs.

## Rules

- The plan is the contract: no unplanned feature, however tempting. Name skipped ideas in one line.
- Keep the diff minimal: only the modules the plan touches.
- New terms not in the glossary get reported for `fullstack-configure`, not silently coined.
- If the stage discovers the frontend contract must change, it stops, updates the plan file and reports — it does not improvise a breaking change.
