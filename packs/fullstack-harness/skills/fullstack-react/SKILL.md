---
name: fullstack-react
description: "Frontend framework rule for the fullstack-harness (React 19.x, pinned versions and gate commands). Loaded on demand by the frontend stage only when fullstack.toml pins frontend_framework_rule = "react". Use for any frontend change on this stack."
user-invocable: true
license: MIT
---

# Framework rule — React

This rule complements the harness core rules (`fullstack-front`, `fullstack-testing`, `fullstack-quality`); it never replaces them. It is loaded **on demand** — it stays out of the context until `fullstack.toml` pins it and a stage follows the link.

## Pre-configuration (pin these)

- **React 19.x** (19.3 current), **React Compiler stable (1.x)** where enabled — memoization is then the compiler's job, not yours. TypeScript strict; Vite (or the repo's bundler); React Router (or the repo's router).
- Meta-framework: Next.js only if the project is already Next — a plain SPA stays a plain SPA; do not migrate as a side effect of a feature.
- Gate: `prettier --check` (format) · `eslint --max-warnings 0` (lint) · the repo's test runner — **Vitest** (or Jest per repo) + **Testing Library** (tests) · `npm run build` (build).

## Architecture mapping (modular, rule `fullstack-front`)

- **Feature folders**: `features/orders/` owns components, hooks, API access; `shared/` holds dumb primitives that import no feature. No `src/components` junk drawer.
- Component contract: props in, render out; feature state in a module-level hook/store; server data through the repo's established cache layer (TanStack Query/SWR or hand-rolled) — not `useEffect` + `useState` copying fetch code per component.
- One API client per module (functions named with the glossary terms, rule `fullstack-glossary`); components never call `fetch` directly.

## React specifics

- **Function components only**; hooks at the top, no conditional hooks. Custom hooks extract *behavior reused by different components*, not lines (rule `fullstack-front`: rule of three).
- React 19 idioms: `use()` for promise/context unwrapping, `useActionState`/`useOptimistic` for form flows, `<form actions>` where the pattern fits — before adding a dependency for what the platform does.
- No manual `useMemo`/`useCallback`/`memo` when the React Compiler is on — only when a measured case justifies it, with a one-line why.
- Derived state is computed in render, not mirrored into `useState`; effects only for synchronizing with the outside world, and they return their cleanup.
- Keys stable and meaningful (record id, not array index at the boundary of reordering).
- Error/loading states at the data layer's consumers; never cut the three states (rule `fullstack-front` boundaries).

## Readability (rule `fullstack-quality`)

- A component a reader scans top to bottom; a `useMemo` chain or a wrapper chain (HOC/render-prop that only forwards) is a finding to flatten.
- Colocation over abstraction: the handler next to the JSX that uses it beats a `handlers.ts` nobody reaches.
