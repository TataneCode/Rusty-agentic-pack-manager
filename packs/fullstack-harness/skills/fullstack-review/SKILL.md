---
name: fullstack-review
description: "Closing review of the full-stack harness pipeline: verify what actually changed, check the changes against the plan and the back/front/testing rules, and re-run the quality gate. Use for stage 4 of the pipeline or to review changes made under the harness."
user-invocable: true
license: MIT
---

# Full-stack review

Stage 4 of the harness. The pipeline's safety net: it verifies what was done, not what was claimed. Delegate to the reviewer agent (`fullstack-reviewer`) when the environment has sub-agents; otherwise execute directly, following the same method.

## Scope

The whole harness change: backend + frontend + tests + config. Identify it with `git diff` (or the VCS equivalent) against the state before stage 1 — never trust the stage reports alone.

## Method

1. **Inventory what changed**: every file, grouped backend / frontend / tests / config. Anything changed that no stage report explains is a finding by itself.
2. **Plan conformance**: the change implements the approved plan — no unplanned feature, nothing from the plan's "in" scope silently missing. Deviations must have been reported; unreported ones are findings.
3. **Rules compliance**, per side:
   - Backend against `fullstack-back.md`: inward dependencies, domain purity, no speculative abstraction.
   - Frontend against `fullstack-front.md`: module boundaries respected, no junk-drawer additions, state layered.
   - Names against `fullstack-glossary.md`: same terms front and back, contract unchanged across the boundary.
   - Tests against `fullstack-testing.md`: the risky logic got a behavior-named test that fails when it breaks.
   - **Readability against over-factorization** (`fullstack-quality.md`): helpers that only shorten, wrappers that only forward, premature DRY, indirection a reader must trace — findings to simplify.
4. **Re-run the quality gate** (`fullstack-quality.md`) on the changes: format → lint → tests (→ build if artifacts). Do not trust the stage's claim; run it.
5. **Findings, ranked** (blocker/major/minor, see `fullstack-quality.md`), each with `file:line`, the problem, and the smallest proposed fix.

## Output

```markdown
## Harness review — [feature]
### Changed
- backend: [files/modules]
- frontend: [files/modules]
- tests/config: [files]
### Plan conformance
[conforms / deviations found: …]
### Rules compliance
[per rule file: ok / findings]
### Gate
format → [result] · lint → [result] · tests → [result]
### Findings
#### Blockers
- B1 — [title] · `file:line` · problem · fix
#### Majors
- M1 — …
#### Minors
- m1 — …
### Verdict
[ready to deliver / fix the N blockers first]
```

## Rules

- Block only on impact: bug, security, data loss, failing gate, scope creep. Style is a minor with the convention cited.
- A solid change gets said so clearly; an empty findings section is a valid result.
- The review proposes fixes, it does not apply them without agreement.
- End with the residual risk: what was skipped or not checked anywhere in the pipeline.
