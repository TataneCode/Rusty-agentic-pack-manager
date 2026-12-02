# Understify workflow — detailed reference

## 1. Build or refresh the graph

```bash
# Code-only corpus: deterministic tree-sitter AST, fully local, no API key
graphify extract --code-only

# Mixed corpus (code + docs + PDFs + media): semantic pass needs a configured
# LLM backend (GEMINI_API_KEY / ANTHROPIC_API_KEY / OPENAI_API_KEY / ...)
graphify extract
```

Output lands in `graphify-out/` (`graph.json`, an interactive HTML view, and a
Markdown report of hubs, communities and suggested questions). Re-run only
after source changes.

## 2. Query for evidence

```bash
graphify query "who calls the pack loader and what does it return?"
graphify path src/domain/pack src/infrastructure/filesystem
graphify explain <node-id>     # why this edge exists
```

Every returned edge carries a confidence tag:

| Tag | Meaning | How to use it in an archify candidate |
|---|---|---|
| `EXTRACTED` | read directly from the source | source evidence: record repo-relative path + line range in the candidate's `sources` |
| `INFERRED` | derived by resolution | keep, but write the inference as a named uncertainty beside the claim |
| `AMBIGUOUS` | several possible targets | do not assert a single edge; either resolve it in the source first or omit it |

`graphify path A B` ends with the path's overall confidence: that of its
weakest hop. A path that crosses an `AMBIGUOUS` hop is a lead, not proof.

## 3. Hand the evidence to archify

Follow the `archify` skill's repository-backed authoring
(`references/repository-authoring.md` inside the `archify` skill):

1. Freeze repository identity (`git rev-parse HEAD`, credential-free
   origin, `git status --short`) into `meta.repository`.
2. Write the candidate with the graphify evidence as `sources` (paths +
   line ranges) and the `INFERRED`/`AMBIGUOUS` items as named uncertainties.
3. Validate and deliver in one gate:

   ```bash
   archify finalize <type> <candidate.json> <output.html> --repo-root <repo-root> --quality showcase --json
   ```

The `--repo-root` gate re-checks asserted facts against committed bytes, so a
graphify edge that does not survive source inspection is repaired or dropped
before delivery — graphify proposes, archify validates.

## 4. Report

Per the `archify` skill's Output section: lead with the artifact link, add
one or two sentences of key takeaway, and disclose any `INFERRED` edge that
reached the diagram plus anything deliberately omitted.
