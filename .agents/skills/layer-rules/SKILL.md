---
name: layer-rules
description: Per-layer DDD rules for this repository (domain, application, infrastructure, presentation) + cross-cutting quality rules. Use this skill as soon as a task touches code in a layer, to load the applicable placement and style rules.
---

# Skill: Rules per layer (shared)

Every procedure that touches a layer's code must respect the corresponding rule files:

These files live at the repository root, in `rules/` (load them with `read_file`):

- `rules/domain.md` — `src/domain/`
- `rules/application.md` — `src/application/`
- `rules/infrastructure.md` — `src/infrastructure/`
- `rules/presentation.md` — `src/presentation/`
- `rules/quality.md` — verification commands and global style

## Quick reminder — dependency flow

```
src/presentation (ui)  →  src/application  →  src/domain  ←  src/infrastructure
```

No outer layer may import an inner layer. Before delivering, check the imports of every modified file.
