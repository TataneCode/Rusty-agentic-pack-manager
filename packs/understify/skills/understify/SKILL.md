---
name: understify
description: "Understand a codebase, then visualize it: query the graphify knowledge graph (graphify-out/) for evidence — callers, paths, change impact, EXTRACTED/INFERRED confidence — then hand that evidence to the archify skills to author a validated, source-backed diagram, explainer or code analysis of the repository. Use when the user asks to understand and/or draw how a real repository works, how two components connect, or what a change touches. Requires the archify and understify-setup skills of this pack."
license: Apache-2.0
metadata:
  version: "1.0.0"
---

# Understify — graphify evidence in, archify diagrams out

This skill orchestrates the two tools of the `understify` pack. It does not
replace the `archify` skill: it feeds it.

- **graphify** answers "how does this codebase fit together?" with a scoped,
  confidence-tagged subgraph instead of re-reading files.
- **archify** turns that evidence into a validated diagram or explainer; its
  `finalize --repo-root <repo-root>` gate re-checks every asserted fact
  against the source, so a wrong graphify edge cannot survive delivery.

## Workflow

Read [Understify workflow](references/understify-workflow.md) before the
first run in a repository.

1. **Ensure the graph exists.** If `graphify-out/` is missing or stale,
   build it: `graphify extract --code-only` for a code-only corpus (fully
   offline, no API key), or `graphify extract` when docs/media should be
   indexed too (needs a configured LLM backend).
2. **Query for evidence.** `graphify query "<question>"` for the requested
   slice, `graphify path A B` to trace a connection end to end. Record each
   edge's confidence tag: `EXTRACTED` edges are source evidence (keep the
   file + line ranges); `INFERRED` / `AMBIGUOUS` edges become named
   uncertainties in the archify candidate.
3. **Author with archify.** Follow the `archify` skill's repository-backed
   authoring path with the collected evidence, then `finalize <type>
   <candidate.json> <output.html> --repo-root <repo-root>`. Graphify
   proposes, archify validates.
4. **Report.** One or two sentences of key takeaway plus the artifact link,
   per the `archify` skill's Output section. State which edges were
   `INFERRED` if any ended up in the diagram.

## Limits (do not cross)

- Never present a graphify subgraph as a finished diagram: the graph is raw
  evidence, the archify artifact is the curated, validated deliverable.
- Never claim runtime behavior from static graph edges; archify's Code
  Analysis rules apply unchanged.
- Do not re-run `graphify extract` on an unchanged repository; re-run only
  after source changes.
- Code-only extraction needs no API key and leaves nothing the machine;
  semantic extraction over docs/media only calls an LLM backend if the user
  configured one.
