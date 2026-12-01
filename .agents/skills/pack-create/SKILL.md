---
name: pack-create
description: Create and publish a new agentic pack (skills, agents, rules, commands) targeting Vibe CLI and Gemini CLI — scaffold a source directory, register it in the pack library with `rapm add`, then verify install/uninstall with the rapm CLI. Use when asked to generate, scaffold or ship a pack.
user-invocable: true
---

# Skill: Pack create

Generate a new **agentic pack** for `rapm` (rusty-agentic-pack-manager) and register it in the pack library with the CLI. Works from any entry point (Vibe Code, Vibe CLI, Gemini CLI): this file is CLI-agnostic and installs unchanged under `.agents/skills/<name>/SKILL.md` (Vibe) and `.gemini/skills/<name>/SKILL.md` (Gemini).

## Operating mode

1. **Frame the pack**: name, purpose, items (skills / agents / rules / commands), target CLIs — default `vibe` + `gemini`.
2. **Check the toolchain**: `rapm` on `PATH` (`rapm help`); config file `$XDG_CONFIG_HOME/rapm/config.toml` (`packs_dir`, `default_cli`) — see [MANUAL.md](../../../MANUAL.md).
3. **Scaffold** the source directory (layout below) with CLI-agnostic content.
4. **Get approval** when the host repository enforces a confirmation gate: present the tree and the item list, wait for explicit agreement. Silence means "do not continue".
5. **Register**: `rapm add <dir> [--name <name>] [--force]`.
6. **Verify**: scratch install/uninstall cycle (below).
7. **Optionally install** the pack into the target repository.

## Source directory layout

```
my-pack/
├── skills/<skill>/SKILL.md      # references/, scripts/... copied recursively
├── agents/<agent>.toml
├── rules/<rule>.md
└── commands/<command>.toml
```

- Each of `agents/`, `skills/`, `rules/`, `commands/` is optional; at least one entry is required. Anything else at the base root is ignored.
- Item name = entry name (directory name, or parent directory for a file source: `skills/tdd/SKILL.md` → `tdd`).
- Pack name: starts with a lowercase letter, then only `[a-z0-9-_]`, max 64 chars.

## CLI-agnostic content (vibe + gemini)

One file per item, **no CLI-specific path inside the content** — destinations come from the CLI profiles at install time:

| kind | Vibe CLI | Gemini CLI |
|---|---|---|
| skill | `.agents/skills/{name}/SKILL.md` | `.gemini/skills/{name}/SKILL.md` |
| agent | `.vibe/agents/{name}.toml` | `.gemini/agents/{name}.toml` |
| rule | `.vibe/rules/{name}.md` | `.gemini/rules/{name}.md` |
| command | `.vibe/commands/{name}.toml` | `.gemini/commands/{name}.toml` |

- `SKILL.md` frontmatter: `name`, `description` (with "use when" triggers), `user-invocable: true` — valid for both CLIs as is.
- Verbose skill → split it: short procedure in `SKILL.md`, details in `references/<topic>.md`.

## Register with the CLI

```bash
rapm add <dir> [--name <name>] [--force]
```

- Writes the pack into the user library (`packs_dir` from the config, else `$XDG_DATA_HOME/rapm/packs/`): canonical layout `<kind>s/<name>/` plus a **generated `pack.toml`** — name, `version = "1.0.0"`, `cli` = union of the loaded CLI profiles that have a template for the item kinds (the shipped profiles include vibe and gemini, so `["vibe", "gemini"]` by default), one `[items.destinations]` per profile.
- An existing pack is refused unless `--force` (it is replaced atomically). Exit codes: `0` success, `1` runtime error, `2` usage error.
- The pack is immediately available in the TUI (the list reloads on every action).

## Verify with a scratch install

```bash
tmp=$(mktemp -d)
rapm install <name> --dest "$tmp"
find "$tmp" -type f          # both layouts, e.g. .agents/skills/<s>/SKILL.md AND .gemini/skills/<s>/SKILL.md
cat "$tmp/packs_index.toml"  # one entry per (pack, cli) with the paths actually copied
rapm uninstall <name> --dest "$tmp"
```

- The headless install targets `default_cli` (config file), else the pack's first declared CLI. To exercise the other CLI headless, set `default_cli` in the config; in the TUI each pack is listed once per CLI row and installs for the selected row — that is how both the vibe and gemini layouts get verified.
- Install refuses an existing destination unless `--force`; `packs_index.toml` is written only after a successful copy.

## Install into the target repository

```bash
rapm install <name> --dest <repo> [--force]   # default dest: current directory
rapm remove <name>                             # delete the pack from the user library
```

## Fallback without rapm

If `rapm` is not installed, create `packs/<name>/` by hand with an explicit `pack.toml` (format and example: [MANUAL.md](../../../MANUAL.md#pack-format)) — explicit `destinations` win over the profile templates, `cli = ["vibe", "gemini"]`.

## Forbidden anti-patterns

- CLI-specific content in a shared item (a hardcoded `.vibe/` or `.gemini/` path inside a `SKILL.md`).
- A pack name outside `[a-z][a-z0-9-_]{0,63}`.
- Registering a directory with none of `skills/` / `agents/` / `rules/` / `commands/`.
- Shipping without the scratch install/uninstall cycle.
- Hand-editing the library copy of the generated `pack.toml` — iterate with `rapm add <dir> --force` instead.

## Verification checklist

- [ ] `rapm add` exited `0` and the generated `pack.toml` declares both `vibe` and `gemini`.
- [ ] The scratch install copied each item under both the vibe (`.agents/`, `.vibe/`) and gemini (`.gemini/`) layouts.
- [ ] `packs_index.toml` recorded the installed paths, and `rapm uninstall` removed them all.
