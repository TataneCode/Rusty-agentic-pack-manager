# Full-stack rule — Quality gate (language-agnostic)

The definition of done for every stage of the harness, whatever the configured languages. The commands come from the harness configuration (`fullstack.toml`, created by the `fullstack-configure` skill); when the configuration names no command for a gate, discover it from the project's manifests (package.json, pyproject, Makefile, CI, …) and use the project's own tooling — never impose one.

## Gate — run in this order, all must pass

1. **Format**: the configured formatter, no diff left.
2. **Lint**: the configured linter, strict (warnings treated as findings).
3. **Tests**: the configured test command, full suite, exit 0.
4. **Build** (only if the delivery concerns a build artifact): the configured build command.

No stage of the harness (backend, frontend, review) may report done with a failing gate. The reviewer agent re-runs the gate on the changes — see `fullstack-review`.

## Principles the gate enforces

- **YAGNI/KISS**: every finding that is speculative code ("for later", unused option, unrequested abstraction) is a blocker, not a style remark.
- **SOLID violations with a real cost** (a module with several jobs, an interface with one speculative implementation) are blockers; cosmetic ones are remarks.
- **Human readability over factorization**: over-factorized code (helpers that only shorten, indirection the reader must trace, premature DRY) is a finding to simplify, not to praise.
- **Minimal diff**: the change touches only what the task requires; unrelated churn is a blocker.

## Findings severity

- **Blocker**: bug, security, data loss, failing gate, broken contract, YAGNI/scope creep.
- **Major**: risky logic without a test, real performance issue, readability damage.
- **Minor**: naming, style preference — cite the convention, never block on it.

## Definition of done

Gate green + rules respected + every deliberate shortcut named (what was skipped, what was not checked, the risk to know) in the stage's closing report.
