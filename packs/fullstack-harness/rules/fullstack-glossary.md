# Full-stack rule — Glossary (language-agnostic)

The ubiquitous language of the project. Skills and agents use these terms in code, tests, commits and docs; they never invent a second name for a concept the glossary already names.

## Where it lives

- The harness configuration file (`fullstack.toml`, created by the `fullstack-configure` skill) carries the project glossary: `glossary = { "<term>" = "<definition>" }`.
- No glossary yet? Use the terms already present in the codebase and the task; list any term you had to coin in your reply so it can be added.

## Rules

1. **One concept, one name**: `user`, `account`, `customer` are not interchangeable — pick the term the domain uses and stick to it, in the backend, the frontend, the API contracts and the tests.
2. **Code speaks the domain**: names in code (`UserActivation`, `placeOrder`, `InvoiceTotal`) come from the glossary, not from technical jargon (`UserManager`, `doStuff`, `calc2`).
3. **API contracts mirror the domain**: field and endpoint names reuse glossary terms unchanged across the front/back boundary — no silent renaming between layers.
4. **New term, new line**: any concept not in the glossary that you had to name gets reported and proposed for the glossary instead of silently spreading.

## When a term is ambiguous

If the task uses a term the glossary defines differently, do not guess: flag the ambiguity, use the glossary meaning, and let the user decide whether the glossary is outdated.
