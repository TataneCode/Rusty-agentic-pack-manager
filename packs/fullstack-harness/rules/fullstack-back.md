# Full-stack rule — Backend (language-agnostic)

Applies to every backend change, whatever the configured language. Single source of truth for backend rules: skills and agents reference this file, they never duplicate it.

## Architecture — domain-centric

Structure the backend around the business domain, not around technical layers or frameworks:

- **Domain first**: business entities, value objects and domain rules live in the core, with no dependency on frameworks, I/O, HTTP or persistence details.
- **Strictly inward** dependency flow: UI/transport → application services → domain ← infrastructure. The domain imports nothing outward; adapters depend on the domain, never the reverse.
- **Ports and adapters**: persistence, messaging, external APIs and transport are adapters behind interfaces owned by the domain or application layer.
- One bounded concern per module/package; a module's public surface states its intent, its internals stay private.

## Principles (non-negotiable)

- **YAGNI**: build only what the task requires. Name in one line what you deliberately skipped.
- **KISS**: the simplest solution that fully works. A clever one-liner that needs decoding is not simple.
- **SOLID**, applied with judgment:
  - one reason to change per class/module (SRP)
  - open to extension only where extension is actually expected — no speculative interfaces (OCP)
  - depend on abstractions only where the seam is real; a single implementation with no planned second is not a seam (DIP)
- Smallest complete change: reuse what exists in the codebase, then the standard library, then an already-installed dependency. Never add a dependency for a few lines.
- Finish the whole change: callers, migrations, fixtures and tests your change breaks are part of the change.

## Human readability over factorization

- **Do not factorize preemptively.** Two similar occurrences are fine; extract only when repetition shows a stable, understood shape (rule of three at most).
- Never create a helper whose only purpose is to make a function shorter. Split by job, never by line count.
- No wrapper, type conversion, option or config knob nobody asked for.
- Name things for what they do, in the project's ubiquitous language (see `fullstack-glossary.md`).
- Comment only the why the code cannot show, in one line.

## Boundaries — never cut

Validation at trust boundaries (input parsing, auth, money, external data), error handling that prevents data loss, security, anything the user asked for.
