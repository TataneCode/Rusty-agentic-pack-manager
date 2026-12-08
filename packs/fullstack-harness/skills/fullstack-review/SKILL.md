---
name: fullstack-review
description: "Closing review of the harness pipeline: verify what changed against the plan and the rules, re-run the quality gate, save the review in reviews/ and loop until the verdict is ready. Use for stage 4 of the pipeline or to review changes made under the harness."
user-invocable: true
license: MIT
---

# Full-stack review

Stage 4 of the harness. The pipeline's safety net: it verifies what was done, not what was claimed. Delegate to the reviewer agent (`fullstack-reviewer`) when the environment has sub-agents; otherwise execute directly, following the same method.

## Scope

The whole harness change: backend + frontend + tests + config. Identify it with `git diff` (or the VCS equivalent) against the state before stage 1 — never trust the stage reports alone. The plan file in `plans/` is the conformance reference.

## Method

1. **Inventory what changed**: every file, grouped backend / frontend / tests / config. Anything changed that no stage report explains is a finding by itself.
2. **Plan conformance**: the change implements the approved plan — no unplanned feature, nothing from the plan's scope silently missing. Deviations must have been recorded in the plan file; unrecorded ones are findings.
3. **Rules compliance** — check the diff against each harness rule (loaded as context, not restated here):
   - `fullstack-back`: inward dependencies, domain purity, no speculative abstraction.
   - `fullstack-front`: module boundaries respected, state layered, no junk-drawer additions.
   - `fullstack-glossary`: same terms front and back, contract unchanged across the boundary.
   - `fullstack-testing`: the risky logic got a behavior-named test that fails when it breaks.
   - `fullstack-quality`: over-factorization (helpers that only shorten, wrappers that only forward, premature DRY, indirection a reader must trace) is a finding to simplify.
   - Pinned framework skills: load the framework skills named by `backend_framework_rule` / `frontend_framework_rule` in `fullstack.toml` and check the diff against them too — unpinned ones are never loaded.
4. **Re-run the quality gate (rule `fullstack-quality`)** on the changes: format → lint → tests (→ build if artifacts). Do not trust the stage's claim; run it.

## Output — saved review

```markdown
# Review: [Feature name] — [date]

## Changed
- backend: [files/modules]
- frontend: [files/modules]
- tests/config: [files]

## Plan conformance
[conforms / deviations found: …]

## Rules compliance
- fullstack-back: [ok / findings]
- fullstack-front: [ok / findings]
- fullstack-glossary: [ok / findings]
- fullstack-testing: [ok / findings]
- fullstack-quality (readability & gate): [ok / findings]

## Gate
format → [result] · lint → [result] · tests → [result]

## Findings
### Blockers
- B1 — [title] · `file:line` · problem · smallest fix
### Majors
- M1 — …
### Minors
- m1 — …

## Residual risk
[what was skipped or not checked anywhere in the pipeline]

## Verdict
[ready to deliver / fix the N blockers first]
```

## Feedback loop — mandatory

1. **Save** the review to `reviews/YYYY-MM-DD-<topic-slug>.md` at the repository root (create `reviews/` if missing). One review file per harness run, updated in place on each iteration.
2. **Report** the findings to the user with the file path cited.
3. **Loop**: blockers (and the majors the user asks for) get fixed, the gate re-run, and the review file updated — findings closed are marked `fixed: <file:line>`, not deleted. Repeat until the verdict is `ready to deliver` or the user stops the loop.
4. **Ready**: the final review file carries the verdict; it is the pipeline's delivery record alongside the plan file in `plans/`.

## Rules

- Block only on impact (rule `fullstack-quality`): bug, security, data loss, failing gate, scope creep. Style is a minor with the convention cited.
- A solid change gets said so clearly; an empty findings section is a valid result.
- The review proposes fixes, it does not apply them without agreement.
