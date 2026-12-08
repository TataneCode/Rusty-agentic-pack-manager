---
name: fullstack-vue
description: "Frontend framework rule for the fullstack-harness (Vue 3.5, pinned versions and gate commands). Loaded on demand by the frontend stage only when fullstack.toml pins frontend_framework_rule = "vue". Use for any frontend change on this stack."
user-invocable: true
license: MIT
---

# Framework rule — Vue

This rule complements the harness core rules (`fullstack-front`, `fullstack-testing`, `fullstack-quality`); it never replaces them. It is loaded **on demand** — it stays out of the context until `fullstack.toml` pins it and a stage follows the link.

## Pre-configuration (pin these)

- **Vue 3.5** (current stable — 3.6 still in RC: do not build production work on it; re-evaluate when it lands). **Vite** build; **Vue Router 4**; **Pinia** for state; `<script setup>` + Composition API, TypeScript strict.
- SFC order: `<script setup>` → `<template>` → `<style scoped>` (keep the repo's existing order if it differs).
- Gate: `vue-tsc --noEmit` (types, run before lint) · `eslint --max-warnings 0` (lint) · `prettier --check` (format) · the repo's test runner — **Vitest** + **Vue Test Utils**/Testing Library (tests) · `npm run build` (build).

## Architecture mapping (modular, rule `fullstack-front`)

- **Feature folders**: `features/orders/` owns its components, composables, store slice and API module; `shared/` holds dumb primitives that import no feature. No `src/components` junk drawer.
- Public surface per feature: a barrel `index.ts` exporting the entry component (and types); cross-feature imports go through it — never deep into `features/orders/components/internal/…`.
- State layering (rule `fullstack-front`): local `ref`/`reactive` for ephemeral UI; a **Pinia store per feature** (setup-style, `defineStore` with composables) for cross-component domain state; server data in a composable/api module (`useFetch`/TanStack Query for Vue or the repo's pattern), not duplicated `watch`+`axios` per component.
- One API module per feature with functions named with the glossary terms (rule `fullstack-glossary`); components never call `axios`/`fetch` directly.

## Vue specifics

- `<script setup>` + `defineProps`/`defineEmits` with types; `defineModel` for two-way bindings (no manual `props`/`emit` passthrough since 3.4).
- Reactivity: `computed` for derived values, `watch`/`watchEffect` only for side effects that must react — no mirrored state (`ref` synced from props), no reactivity archeology (`reactive` spread into non-reactive copies).
- `ref` naming: `const orders = ref([])` used as `orders.value` in script, `orders` in template — no `shallowRef`/`triggerRef` without a measured reason.
- Forms: native `v-model` on inputs; validation at the boundary (VeeValidate per repo or plain computed guards) — same rules both sides.
- Routing: lazy route components per feature (`() => import(...)`), guards as composable-based functions.

## Readability (rule `fullstack-quality`)

- Template a reader scans top to bottom: no deeply nested `v-if`/`v-for` chains (extract the child component by job, not by line count); a composable exists for behavior reused by different components, not to shorten a setup.
- No options-API/component-API mixing inside one module — match the module's existing style, which is `<script setup>` unless the module predates it.
