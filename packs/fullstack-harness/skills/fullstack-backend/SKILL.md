---
name: fullstack-backend
description: "Implement the backend part of an approved full-stack plan: domain-centric code under the back rules, with the quality gate green, then hand off to the frontend stage. Use for stage 2 of the harness pipeline or for any backend-only change under the harness."
user-invocable: true
license: MIT
---

# Full-stack backend

Stage 2 of the harness. Implements the backend section of the approved plan. Delegate the implementation to the backend dev agent (`fullstack-backend-dev`) when the environment has sub-agents; otherwise execute directly, following the same rules.

## Inputs

- The approved plan (or the previous stage report when resuming).
- `fullstack.toml`: backend language, glossary, extra rules, gate commands.
- Rules: `fullstack-back.md` (architecture + principles), `fullstack-testing.md` (tests), `fullstack-quality.md` (gate).

## Procedure

1. **Re-read the plan's backend section and contract.** The contract is fixed: implement it exactly; if it cannot be implemented as planned, stop and say why before coding.
2. **Read the target modules entirely** before modifying them; list the places your change must reach (callers, tests, fixtures, config, migrations).
3. **Implement domain-first** (`fullstack-back.md`): entities and rules in the core, adapters behind interfaces, strictly inward dependencies, the configured language's idioms.
4. **Tests alongside** (`fullstack-testing.md`): the planned unit tests, the contract integration test. A bugfix starts with its failing regression test.
5. **Anti-surfactorization discipline** — the code stays humanly readable:
   - No premature abstraction: two similar occurrences stay duplicated; extract at the stable third.
   - No helper that only shortens; no wrapper that only forwards; no option nobody asked for.
   - Between the clever one-liner and the plain five lines a reader gets at a glance, take the five lines.
6. **Run the gate** (`fullstack-quality.md`): format → lint → tests, all green. Red gate = the stage is not done.
7. **Report** with the stage report format (see `fullstack-harness`): done, gate, skipped/risks, and the contract facts the frontend stage needs.

## Rules

- The plan is the contract: no unplanned feature, however tempting. Name skipped ideas in one line.
- Keep the diff minimal: only the modules the plan touches.
- New terms not in the glossary get reported for `fullstack-configure`, not silently coined.
- If the stage discovers the frontend contract must change, it stops and reports — it does not improvise a breaking change.
