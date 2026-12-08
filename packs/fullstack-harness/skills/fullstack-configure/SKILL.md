---
name: fullstack-configure
description: "Configure the full-stack harness for the current project: pin the frontend language, the backend language, an optional glossary and optional extra rules, then write fullstack.toml. Use at harness start, when a config value is missing or wrong, or when asked to change the configured stack."
user-invocable: true
license: MIT
---

# Full-stack configure

The harness is language-agnostic: this skill is where the project pins its concrete stack. It writes one file, `fullstack.toml`, at the repository root. The other skills and agents read it; they never guess the stack.

## Procedure

1. **Discover** before asking: read the manifests at the root (`package.json`, `pyproject.toml`, `go.mod`, `Cargo.toml`, `pom.xml`, `composer.json`, …), the CI config, the existing source layout. Propose detected values; ask only what discovery cannot resolve.
2. **Collect**:
   - `backend_language` — e.g. `python`, `node`, `rust`, `dotnet` (+ framework if obvious).
   - `frontend_language` — e.g. `typescript`, `javascript`, `dart`, `kotlin`, `swift` (+ framework if obvious).
   - `backend_framework_rule` / `frontend_framework_rule` — the harness ships ready-made framework best-practice rules in `rules/frameworks/`: back `dotnet` (.NET 10), `nest` (NestJS 12), `rust` (Axum), `python` (FastAPI); front `angular` (v22), `react` (19.x), `vue` (3.5). Pin the matching one(s); the stages then apply exactly these. A framework outside this list gets no rule — say so instead of improvising one.
   - `glossary` (optional) — `{ term = definition }`, the project's ubiquitous language (see `fullstack-glossary.md`).
   - `extra_rules` (optional) — paths to additional rule files the stages must load on top of the harness rules.
   - `gate` (optional) — concrete commands: `format`, `lint`, `test`, `build`. Absent → the framework rules name the preconfigured defaults per stack; record the chosen ones in the file.

The framework rules are **preconfigured with the current LTS/stable versions** and carry the gate commands per stack — pinning one is the fastest way to a working configuration. Once the stack is pinned, the unused framework rules in the installed rules directory can be deleted to save context; the two chosen ones stay.
3. **Write** the file (merge with an existing one; never drop keys the user set):

```toml
# fullstack-harness configuration
backend_language = "python"          # e.g. framework: "python/fastapi"
frontend_language = "typescript"     # e.g. framework: "typescript/react"
backend_framework_rule = "python"    # one of: dotnet, nest, rust, python
frontend_framework_rule = "react"    # one of: angular, react, vue

[glossary]
Order = "A confirmed purchase, immutable once shipped"

# [extra_rules]
# conventions = "docs/conventions.md"

[gate]
# format = "ruff format ."
# lint   = "ruff check ."
# test   = "pytest"
# build  = ""
```

4. **Validate with the user**: show the resulting file and the gate commands **before writing**, then write it. A wrong gate command blocks the whole pipeline at every stage.
5. **Report**: one line per detected/proposed/asked value, and what remains unknown.

## Rules

- Only `fullstack.toml` is written; no scaffolding, no dependency installation, no tooling setup — that is the stages' job, on demand.
- Configuration is per repository: the file sits at the root and is committed with the project.
- Changing the stack later = rerun this skill; stages pick up the new values on their next run.
- Language-agnostic content only: no CLI-specific paths in this file's discussion; the harness skills stay agnostic, the config carries the concrete choices.
