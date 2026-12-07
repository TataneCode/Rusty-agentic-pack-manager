# understify — prerequisites and orchestration

Sources: [tt-a1i/archify](https://github.com/tt-a1i/archify) (Apache-2.0),
[Graphify-Labs/graphify](https://github.com/Graphify-Labs/graphify) (Apache-2.0)
and [haydenschmitty/floorplan](https://github.com/haydenschmitty/floorplan)
(MIT, skill and scripts vendored as-is).

The `understify` pack combines three local-first tools:

- **graphify** builds a queryable knowledge graph of the current repository
  (`graphify-out/`): deterministic tree-sitter AST extraction for code
  (no LLM, nothing leaves the machine), `graphify query "<question>"` and
  `graphify path A B` return scoped subgraphs whose edges carry a confidence
  tag (`EXTRACTED` = read from the source, `INFERRED` = derived,
  `AMBIGUOUS` = several possible targets).
- **archify** produces validated interactive HTML diagrams, explainers,
  codebase Architecture Diagnosis and PR visuals. The `archify` and
  `archify-pr` skills are prompt wrappers around the `archify` CLI.

## Prerequisites

- **Node.js >= 18** and **npm**: the archify CLI is installed globally with
  `npm install -g archify` (run the `understify-setup` skill to do it and
  verify with `archify doctor`). Run CLI commands as `archify <command>`
  (binary on PATH), not `node bin/archify.mjs`. Generated artifacts live in
  `.archify/<type>-<slug>-<timestamp>/` under the working directory.
- **Python 3 + uv**: the graphify CLI is installed with
  `uv tool install "graphifyy[mcp]"` and registered for the target CLI with
  `graphify install --platform gemini` (Gemini CLI) or
  `graphify install --platform agents` (Vibe CLI and other Agent Skills
  hosts). Code-only extraction (`graphify extract --code-only`) needs no API
  key; semantic extraction over docs/media uses an LLM backend only if one is
  configured.

## Orchestration rules

1. When `graphify-out/` exists in the working repository, treat codebase
   questions as graphify queries first (`graphify query` / `graphify path`)
   instead of re-reading files. Map graphify confidence tags onto archify
   evidence: `EXTRACTED` edges are source evidence (record path + line
   ranges); `INFERRED` / `AMBIGUOUS` edges become named uncertainties in the
   candidate.
2. Graphify supplies evidence; it never replaces archify's authoring.
   Every diagram of a real codebase is still validated by archify against the
   source (`finalize --repo-root <repo-root>`), which catches any
   hallucinated edge.
3. Do not run `graphify extract` again on an unchanged repository; re-run it
   only after source changes, and keep the analysis scoped to the question.
4. **floorplan** is the pack's interactive map: a zoomable node-graph of the
   whole codebase (or several repos side by side) saved as a self-contained
   `floorplan/index.html`, plus an automatic health check. The scripts are
   vendored in the skill (Node.js >= 18, zero dependency): run them as
   `node <skill-dir>/scripts/<script>.mjs <root>`, never commit `floorplan/`
   (it ignores itself). Prefer graphify + archify for evidence-backed
   diagrams of a slice; use floorplan when the user wants a whole-codebase
   map to explore, onboard or share. The map's Ask bar needs the Claude Code
   or Codex CLI on the machine; under Vibe CLI and Gemini CLI the map itself
   works fully.
