---
name: fullstack-harness
description: "Full-stack development harness orchestrator: run a feature end to end in stages — plan, then backend, then frontend, then review — with a handoff report between stages and feedback loops on the plan and the review. Use when asked to build, evolve or fix a full-stack feature whatever the languages, or to resume the pipeline at a given stage."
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

1. **Plan** — `fullstack-plan`: frame the need, produce the humanized plan, **save it in `plans/`** and iterate with the user until it is approved. No code before approval.
2. **Backend** — `fullstack-backend`: implement the backend tasks of the saved plan via the backend dev agent, under rule `fullstack-back` plus the framework skill pinned by `backend_framework_rule` (loaded on demand — unpinned framework skills stay out of the context).
3. **Frontend** — `fullstack-frontend`: implement the frontend tasks via the frontend dev agent, under rule `fullstack-front` plus the framework skill pinned by `frontend_framework_rule`.
4. **Review** — `fullstack-review`: review the whole change via the reviewer agent, **save the review in `reviews/`** and loop until the verdict is ready.

Stage order is default, not dogma: a pure-frontend or pure-backend feature skips the absent stage — say so in one line instead of inventing work.

## Artifacts

The pipeline leaves a written trail:

- `fullstack.toml` — the configuration (languages, glossary, extra rules, gate commands).
- `plans/YYYY-MM-DD-<topic>.md` — the approved plan, updated in place when a stage deviates.
- `reviews/YYYY-MM-DD-<topic>.md` — the closing review, updated in place through the feedback loop.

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
- The plan file is the contract: a stage that must deviate from it updates the file first, then reports.
- The final reply after the review stage: overall verdict + what was skipped, not checked, and the risk to know.
