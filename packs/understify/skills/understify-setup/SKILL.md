---
name: understify-setup
description: "Install both CLIs of the understify pack: the archify CLI (npm package `archify`, requires Node.js >= 18) and the graphify CLI (Python package `graphifyy[mcp]`, via uv), then register graphify for the target agent CLI (`graphify install --platform gemini|agents`). Use when archify or graphify commands are missing, when the user asks to set up understify, or when a diagram request fails because a CLI is not installed."
license: Apache-2.0
---

# Understify setup — install both CLIs (archify via npm, graphify via uv)

The `archify`, `archify-pr` and `understify` skills are prompt wrappers: every
diagram, explainer, story or PR visual is produced by the `archify` CLI
(`bin/archify.mjs` inside the npm package), and the knowledge-graph queries
are produced by the `graphify` CLI. This skill installs both binaries.

## 1. Check the prerequisites

```bash
node --version   # must be >= 18 (archify package `engines` field)
npm --version
python3 --version
uv --version     # https://docs.astral.sh/uv/ if missing
```

If Node.js is missing or older than 18, stop and tell the user to install
Node.js 18+ first (https://nodejs.org or their package manager). If `uv` is
missing, tell the user to install it. Do not proceed without them.

## 2. Install archify globally

```bash
npm install -g archify
```

## 3. Install graphify

```bash
uv tool install "graphifyy[mcp]"
# add the [gemini] extra if you want LLM extraction via the Gemini API:
# uv tool install "graphifyy[mcp,gemini]"
```

Code-only extraction (`graphify extract --code-only`) runs fully offline and
needs no API key; only the semantic pass over docs/PDFs/media calls an LLM
backend, and only if one is configured.

## 4. Register graphify for the target CLI

```bash
# Gemini CLI: native platform install (writes the extension + /graphify skill)
graphify install --platform gemini

# Vibe CLI: no dedicated vibe platform, use the generic Agent Skills install
graphify install --platform agents
```

## 5. Verify the installations

```bash
command -v archify     # binary on PATH, e.g. /usr/local/bin/archify
archify --version      # expect 3.3.4 or newer
archify doctor         # self-check reported by the installed package

command -v graphify
graphify --version
```

Report the resolved binary paths and versions. If `doctor` reports problems,
relay them verbatim and stop — do not try to fix the package.

## 6. Using the skills afterwards

With a global install, run CLI commands as `archify <command>` and
`graphify <command>` (binaries on PATH) instead of `node bin/archify.mjs
<command>`. Schemas, examples and references resolve inside the installed
archify package (`$(npm root -g)/archify/`). Archify artifacts go to
`.archify/<type>-<slug>-<timestamp>/` and graphify output to `graphify-out/`
in the working directory, as described by the `archify` and `understify`
skills.
