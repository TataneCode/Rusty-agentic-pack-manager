---
name: fullstack-dotnet
description: "Backend framework rule for the fullstack-harness (.NET 10 / ASP.NET Core, pinned versions and gate commands). Loaded on demand by the backend stage only when fullstack.toml pins backend_framework_rule = "dotnet". Use for any backend change on this stack."
user-invocable: true
license: MIT
---

# Framework rule — .NET (ASP.NET Core)

This rule complements the harness core rules (`fullstack-back`, `fullstack-testing`, `fullstack-quality`); it never replaces them. It is loaded **on demand** — it stays out of the context until `fullstack.toml` pins it and a stage follows the link.

## Pre-configuration (pin these)

- **.NET 10** (LTS, supported to Nov 2028) — C# 14, `net10.0` target. Do not start new work on .NET 8/9 (both out of support since Nov 2026).
- ASP.NET Core minimal APIs or controllers; **EF Core 10** for persistence; `xunit` + `FluentAssertions` for tests.
- Gate: `dotnet format --verify-no-changes` (format) · `dotnet build -warnaserror` + analyzers (lint) · `dotnet test` (tests) · `dotnet publish -c Release` (build).
- NRT (`nullable`) enabled and clean: no suppressions, no `!` except at true seams.

## Architecture mapping (domain-centric, rule `fullstack-back`)

- Solution layout: `Domain/` (entities, value objects, domain services — **zero framework references**), `Application/` (use cases, DTOs, port interfaces), `Infrastructure/` (EF Core `DbContext`, repositories, external adapters), `Api/` (controllers/endpoint filters, DI composition root).
- Domain stays **POCO**: no EF attributes in the domain — mapping in `IEntityTypeConfiguration<T>` on the infrastructure side. No `[ApiController]`-time logic in entities.
- Interfaces point inward: `Application` defines `IOrderRepository`; `Infrastructure` implements it. DI registration in the composition root only, `Program.cs`.
- Errors: `Result`-style or one exception type per layer translated at the API boundary into ProblemDetails (`application/problem+json`) — no `string` errors, no leak of EF exceptions to clients.

## .NET specifics

- Async end to end: no `.Result`/`.Wait()`, no sync-over-async — blocking calls belong in `Task.Run` only at true sync seams.
- `record` for DTOs and value objects, `sealed` by default, primary constructors where they read well.
- EF Core: `AsNoTracking` for reads, `AsSplitQuery` only when measured, migrations checked in, no runtime `EnsureCreated`.
- Validation at the trust boundary (endpoint filters / FluentValidation) and invariants in the entity setters — never only in the controller.
- DI lifetimes: `Singleton` only for stateless thread-safe services; nothing ambient (`static` mutable state).
- Config through `IOptions<T>` bound and validated at startup; never `Environment.GetEnvironmentVariable` scattered in code.

## Readability (rule `fullstack-quality`)

- One file per type by default; no regions; no `partial` except for generated code.
- LINQ stays a pipeline a reader can scan — no multi-line nested lambdas; a `foreach` beats a clever query.
