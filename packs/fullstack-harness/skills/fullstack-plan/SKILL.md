---
name: fullstack-plan
description: "Plan a full-stack feature before any code: restate the need, define scope, API contracts between back and front, risks, then save the humanized plan in plans/ and iterate with the user until approval. Use at the start of the harness pipeline or before any non-trivial full-stack change."
user-invocable: true
license: MIT
---

# Full-stack plan

Stage 1 of the harness. Output: one **saved, approved** plan in `plans/` that the backend and frontend stages implement. The plan is the contract between the stages — vague here means churn everywhere else.

## Inputs

- The need, as the user stated it.
- `fullstack.toml` (front/back languages, glossary, extra rules) — if absent, run `fullstack-configure` first.
- The existing code: the modules the change will touch, their conventions.
- The harness rules, already loaded as context: `fullstack-back`, `fullstack-front`, `fullstack-glossary`, `fullstack-testing`, `fullstack-quality` — apply them; do not restate them.

## Procedure

1. **Restate the need** in two or three sentences. A vague request ("build me X") plans the smallest version that does the core job; say what the smaller version is and let the user widen it.
2. **Frame the scope** (rule `fullstack-quality` mindset):
   - List every place the change must reach: backend modules, frontend modules, contracts, tests, fixtures, config, migrations.
   - Name what is explicitly **out of scope** — features, options and flexibility nobody asked for. YAGNI is a planning decision, not a coding accident.
3. **Design the contract first**: the API/DTO contract between back and front is the plan's centerpiece — resources, fields, error shapes, named with the glossary terms (rule `fullstack-glossary`). Both stages implement the same contract, unchanged.
4. **Split back/front**: for each side, the modules touched, the domain rule or UI behavior to add, the state/persistence implications — per rules `fullstack-back` and `fullstack-front`.
5. **Testing plan**: per side, the behaviors that get a test (rule `fullstack-testing`) and the integration test at the contract boundary.
6. **Risks**: edge cases, migration/data concerns, the riskiest decision — one line each.

## Output — humanized plan (writing-plans format)

Write the plan in Markdown, structured for a human reader (Goal / Prerequisites / Tasks with one component per task and a verification per step / Order and dependencies / Out of scope / Review vigilance points):

```markdown
# Plan: [Feature name]

## Goal
[One sentence: what the reader will be able to do afterwards]

## Prerequisites
- [tools/versions/dependencies]

## Tasks

### Task 1: [Component]
- Files touched: `path/to/file`
- Steps:
  1. [action]
- Verify: `[command]` → [expected result]

### Task 2: …

## Order and dependencies
[Task 2 depends on task 1, …]

## Out of scope
[What this plan does NOT do — cuts off drift]

## Review
[Vigilance points for the closing review]
```

Plus the harness specifics: the back/front contract section, and per-side testing notes.

## Feedback loop — mandatory

1. **Save** the plan to `plans/YYYY-MM-DD-<topic-slug>.md` at the repository root (create `plans/` if missing).
2. **Present** it to the user: summary in the conversation, file path cited.
3. **Iterate**: collect the user's feedback, revise the saved file, repeat. Each revision updates the same file — one plan, one file, its current state.
4. **Approved**: the user agrees → mark the plan header with `Status: approved` and the date; the next stage works from the saved file. A stage that later deviates updates the plan file first, then reports the deviation.

## Rules

- Plan the smallest complete change; a plan that needs more than its sections hold has scope creep.
- Do not design abstractions "for later": plan the code that will exist, name the extension point only if the need justifies it.
- No code before the `Status: approved` marker.
