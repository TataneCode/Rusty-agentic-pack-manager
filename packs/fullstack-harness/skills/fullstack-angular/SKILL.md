---
name: fullstack-angular
description: "Frontend framework rule for the fullstack-harness (Angular 22, pinned versions and gate commands). Loaded on demand by the frontend stage only when fullstack.toml pins frontend_framework_rule = "angular". Use for any frontend change on this stack."
user-invocable: true
license: MIT
---

# Framework rule — Angular

This rule complements the harness core rules (`fullstack-front`, `fullstack-testing`, `fullstack-quality`); it never replaces them. It is loaded **on demand** — it stays out of the context until `fullstack.toml` pins it and a stage follows the link.

## Pre-configuration (pin these)

- **Angular 22** (current major, June 2026; Angular 20 is EOL since Nov 2026 — upgrade before extending). TypeScript strict.
- Standalone components by default (no NgModules), **signals** for reactivity, **zoneless** change detection (default since v21), `OnPush` (default since v22), **Signal Forms** for forms.
- SSR via the CLI's built-in Angular SSR/Prerender support where the app already uses it — do not introduce a second meta-framework.
- Gate: `ng generate` for scaffolds (hand-written boilerplate drifts) · `ng lint` (lint) · `ng test` (unit, Karma/Jest per repo) · `ng build` (build) · prettier/eslint per repo config.

## Architecture mapping (modular, rule `fullstack-front`)

- **Feature folders, not type folders**: `features/orders/` owns its components, service, routes; `shared/` holds only dumb primitives (button, input, date pipe) that import no feature. No `app/components` junk drawer.
- Public surface via standalone exports: a feature exposes one entry component + one route config; cross-feature access goes through that, never via deep relative imports.
- State: signals (`signal`/`computed`/`effect`) for view state and client state; server data through a per-feature service using `resource()`/`httpResource` (or the repo's established data-access pattern) — keep server cache out of component fields.
- DI per feature (`providers` on the route/component), not global singletons for feature state; app-wide concerns (auth, config) only in `providedIn: 'root'`.

## Angular specifics

- Zoneless + OnPush: do not fight the change detector — derive views from signals (`computed`), no manual `detectChanges`, no `markForCheck`.
- Templates read declaratively: no method calls in bindings doing heavy work (call in a `computed`); track loops with `track` (or `trackBy`) — required since v17, enforced by the compiler in newer majors.
- Reactive forms (Signal Forms) validated at the boundary; submit paths test the validity state, not DOM scraping.
- Routing: lazy `loadComponent`/`loadChildren` per feature; guards as functional guards; no eager import of another feature's module.
- HTTP through a typed client (`inject(HttpClient)` behind a feature service) — components never call `HttpClient` directly; API paths mirror the glossary (rule `fullstack-glossary`).

## Readability (rule `fullstack-quality`)

- No `HostBinding`/`HostListener` archaeology on new code; `@Input()`/`@Output()` signal forms (`input()`/`output()`) unless the repo predates them.
- A component template longer than the screen: split by job (child/partial), never into helper components that only exist to shorten.
