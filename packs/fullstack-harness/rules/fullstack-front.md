# Full-stack rule — Frontend (language-agnostic)

Applies to every frontend change, whatever the configured language or framework. Single source of truth for frontend rules: skills and agents reference this file, they never duplicate it.

## Architecture — modular

Structure the frontend as a set of cohesive modules, not a pile of pages:

- **Module first**: group by feature/domain (a `users` module, an `orders` module), not by technical kind (a `components` junk drawer, a `utils` heap).
- Each module owns its components, state, styles and API access; its public surface is an explicit export list. Cross-module access goes through that surface, never through internal paths.
- **Dependency direction**: shared/ui primitives ← feature modules ← app shell. A shared primitive never imports a feature.
- **State layering**: local component state for ephemeral UI, module state for cross-component domain state, server data kept separate from client state (cache/sync layer, whatever the stack provides).
- Components stay presentational and dumb when possible; logic lives in module-level functions/services, which makes it testable.

## Principles (non-negotiable)

- **YAGNI**: no speculative props, options, themes, "for later" abstractions. Name in one line what you skipped.
- **KISS**: the markup/state expression the framework makes natural. No clever tricks a reader must decode.
- **SOLID** at module level: a module has one job; extension of a module happens through its composition, not by stuffing it with flags.
- Reuse before create: a house component beats a new one; an existing design-system primitive beats the house component.

## Human readability over factorization

- **Do not factorize preemptively.** Two similar components are fine; extract a shared one only when the shape is stable and understood (rule of three at most).
- No abstraction layer (HOC, wrapper, render-prop, generic) that only forwards props or calls.
- Keep data in the form the platform gives you; no mapping/munging to fit a speculative abstraction.
- Prefer duplication a reader can follow over indirection she must trace.
- Name things for what they do, in the project's ubiquitous language (see `fullstack-glossary.md`).

## Boundaries — never cut

Accessibility (labels, keyboard, focus), validation of user input before submission, error states and loading states, anything the user asked for.
