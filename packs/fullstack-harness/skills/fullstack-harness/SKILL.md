---
name: fullstack-harness
description: "Full-stack development harness orchestrator: run a feature end to end in stages — plan, then backend, then frontend, then review — with a handoff report between stages. Use when asked to build, evolve or fix a full-stack feature whatever the languages, or to resume the pipeline at a given stage."
user-invocable: true
license: MIT
---

# Full-stack harness

A staged pipeline for full-stack development, language-agnostic. Each stage is a separate skill with its own rules; this skill orchestrates them and never duplicates their content. Senior-dev mindset throughout (inspired by ponytail, MIT): the smallest change that fully solves the problem, humanly readable code.

## Configuration — read first

Read the harness configuration file `fullstack.toml` at the repository root.

- Present with front/back languages, glossary and quality-gate commands known → proceed.
- Missing or partial → run the `fullstack-configure` skill **before anything else** and let the user validate the configuration.

## Stages, in order

1. **Plan** — `fullstack-plan`: frame the need, produce the implementation plan (scope, contracts, risks). The user approves the plan before any code.
2. **Backend** — `fullstack-backend`: implement the backend part of the plan via the backend dev agent, under `fullstack-back` rules.
3. **Frontend** — `fullstack-frontend`: implement the frontend part via the frontend dev agent, under `fullstack-front` rules.
4. **Review** — `fullstack-review`: review the whole change (what changed, rules compliance, quality gate) via the reviewer agent.

Stage order is default, not dogma: a pure-frontend or pure-backend feature skips the absent stage — say so in one line instead of inventing work.

## Handoff between stages

Each stage ends with a short handoff report the next stage consumes:

```markdown
## Stage report — [stage]
### Done
- [what was implemented, file:module level]
### Gate
- format → [pass/fail] · lint → [pass/fail] · tests → [pass/fail]
### Skipped / risks
- [one or two lines: what was skipped, not checked, risks]
### For the next stage
- [contracts, names, decisions the next stage needs]
```

A stage with a failing gate does not hand off: it fixes or reports the blocker. Never let a stage silently absorb the previous stage's debt.

## Resuming

The pipeline is resumable: the user names the stage (`/fullstack-back`, `/fullstack-front`, `/fullstack-review`), the skill loads the last stage report and continues from there. No report → run the plan stage first.

## Discipline

- One stage at a time; do not start the frontend while the backend gate is red.
- The plan is the contract: a stage that must deviate from it says so and why, before coding.
- The final reply after the review stage: overall verdict + what was skipped, not checked, and the risk to know.
