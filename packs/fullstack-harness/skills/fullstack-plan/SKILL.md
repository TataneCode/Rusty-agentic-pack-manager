---
name: fullstack-plan
description: "Plan a full-stack feature before any code: restate the need, define scope, API contracts between back and front, risks, and the staged implementation order. Use at the start of the harness pipeline or before any non-trivial full-stack change."
user-invocable: true
license: MIT
---

# Full-stack plan

Stage 1 of the harness. Output: one approved plan the backend and frontend stages implement. The plan is the contract between the stages — vague here means churn everywhere else.

## Inputs

- The need, as the user stated it.
- `fullstack.toml` (front/back languages, glossary, extra rules) — if absent, run `fullstack-configure` first.
- The existing code: the modules the change will touch, their conventions.

## Procedure

1. **Restate the need** in two or three sentences. A vague request ("build me X") plans the smallest version that does the core job; say what the smaller version is and let the user widen it.
2. **Frame the scope** (senior-dev mindset):
   - List every place the change must reach: backend modules, frontend modules, contracts, tests, fixtures, config, migrations.
   - Name what is explicitly **out of scope** — features, options and flexibility nobody asked for. YAGNI is a planning decision, not a coding accident.
3. **Design the contract first**: the API/DTO contract between back and front is the plan's centerpiece — resources, fields, error shapes, named with the glossary terms. Both stages implement the same contract, unchanged.
4. **Split back/front**: for each side, the modules touched, the domain rule or UI behavior to add, the state/persistence implications. Respect the architecture rules: domain-centric backend (`fullstack-back.md`), modular frontend (`fullstack-front.md`).
5. **Testing plan**: per side, the behaviors that get a test (see `fullstack-testing.md`) and the integration test at the contract boundary.
6. **Risks**: edge cases, migration/data concerns, the riskiest decision — one line each.
7. **Present the plan** for approval. No code before agreement.

## Output

```markdown
## Plan — [title]
### Need
[2–3 sentences]
### Scope
- [in: …]
- [out: …]
### Contract (back ↔ front)
[resources, fields, errors — glossary terms]
### Backend
- [modules, domain rules, persistence]
### Frontend
- [modules, components, state]
### Tests
- [behaviors per side + contract integration]
### Risks
- [one line each]
### Skipped
- [one line: options not planned, why]
```

## Rules

- Plan the smallest complete change; a plan that needs more than its sections hold has scope creep.
- Do not design abstractions "for later": plan the code that will exist, name the extension point only if the need justifies it.
- If the plan must deviate during implementation, the stage says so and why — the plan is updated, not silently ignored.
