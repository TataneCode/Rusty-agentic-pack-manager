---
name: fullstack-nest
description: "Backend framework rule for the fullstack-harness (NestJS 12 / Node 22 LTS, pinned versions and gate commands). Loaded on demand by the backend stage only when fullstack.toml pins backend_framework_rule = "nest". Use for any backend change on this stack."
user-invocable: true
license: MIT
---

# Framework rule — NestJS (Node.js + TypeScript)

This rule complements the harness core rules (`fullstack-back`, `fullstack-testing`, `fullstack-quality`); it never replaces them. It is loaded **on demand** — it stays out of the context until `fullstack.toml` pins it and a stage follows the link.

## Pre-configuration (pin these)

- **NestJS 12** (current major, since Aug 2026) on **Node.js 22 LTS** — minimum Node 20.19/22.12 for the current platform packages; TypeScript 5.x strict mode.
- Platform: Express (default) or Fastify — keep the repo's existing choice, do not switch mid-project.
- ORM: the repo's existing one (Prisma / TypeORM); never introduce a second ORM for a few lines.
- Gate: `npm run format` (Prettier) · `npm run lint` (ESLint, `--max-warnings 0`) · `npm test` (Jest) · `npm run build` (build).

## Architecture mapping (domain-centric, rule `fullstack-back`)

- Nest's module system is the domain boundary: one `Module` per bounded concern (`OrdersModule`, `InvoicingModule`); no `SharedModule` that everything imports — shared code is a small leaf module.
- Layering inside a module: `controller` (transport, DTOs) → `service` (use case) → domain (plain TS classes/functions, **no `@nestjs/*` import**) → repository interface implemented by a provider.
- Domain classes are framework-free: no decorators, no Nest imports — DI wires them at the edges, the core stays plain TypeScript.
- Controllers are thin: parse/validate DTO (`class-validator` + `whitelist: true`, `forbidNonWhitelisted: true` globally), delegate, map the response. Business rules never live in a controller.
- Cross-cutting via the pipeline: guards (auth), pipes (validation), interceptors (mapping), filters (error → uniform error shape). Pick the right one; do not stack interceptors doing a guard's job.

## NestJS specifics

- Validation at the trust boundary is the global `ValidationPipe` — DTO fields typed and annotated; never trust `req.body` shapes.
- No service reaching into another module's provider directly except via its exported public interface (`exports:` is the module's contract).
- `async` services end to end; no `Promise.all` on dependent calls, no unhandled rejections — the exception filter plus `Result`-style returns for expected domain failures.
- Config through `@nestjs/config` with a validated shape (zod/class-validator) at startup; no `process.env` scattered in services.
- Testing: unit tests on services with mocked repositories via `Test.createTestingModule`; e2e (`supertest`) on the API contract per rule `fullstack-testing`.

## Readability (rule `fullstack-quality`)

- One file per class (`ClassName.class.ts` / `.service.ts` / `.module.ts` conventions kept); decorator stacks stay short — a handler with 5+ decorators is doing too many jobs.
- Interfaces only where a seam exists: the repository interface yes; a `UserServiceInterface` with one implementation is ceremony.
