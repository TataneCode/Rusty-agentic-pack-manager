# Full-stack rule — Testing (language-agnostic)

Applies to every change, whatever the configured language or test framework. Single source of truth for testing rules: skills and agents reference this file, they never duplicate it.

## What gets a test

- Every new non-trivial logic: a branch, a loop, a parser, money, security, a data write, a state transition.
- Trivial changes (pure formatting, copy, a one-line constant) need none.
- A bugfix starts with a **failing regression test** that reproduces the bug, then the fix, then the test passes. No fix without its test.

## Pyramid, applied lazily

1. **Unit tests** first: fast, isolated, next to the code, one behavior per test. Name the behavior, not the method (`rejects_an_expired_token`, not `test_token_3`).
2. **Integration tests** at the boundaries: API contract front↔back, persistence, one per trust boundary that the change touches — not one per CRUD pair.
3. **End-to-end** only for the few flows that cross every boundary (the ones the user would demo). E2E tests are expensive; few of them, testing flows, not details.

## Conventions

- Test the **contract**, not the implementation: a test that breaks on a refactor with identical behavior tests the wrong thing.
- Frontend: user-visible behavior (render, interaction, accessible output) over internal state snapshots.
- Backend: domain and application logic in units; adapters behind their interface, with the real dependency only in integration.
- Every test is independent and repeatable: no shared mutable fixtures, no order dependency, no reliance on the network or the clock without an injected source.
- One small test beats coverage theater: a test must **fail when the behavior breaks**, or it decorates.

## When tests are skipped

Name it: end the reply with what is untested and why. A shortcut with a known limit gets a code comment in the form `shortcut: <the limit>, <when to upgrade>`.
