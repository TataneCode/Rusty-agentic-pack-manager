# Framework rule — Rust backend (Axum)

Backend rule for the fullstack-harness when `backend_language = "rust"`. The recommended backend framework is **Axum** (Tokio team, `axum 0.8.x`, MSRV 1.80) — the de-facto default for new Rust services; Actix Web remains a valid choice when the repo already uses it. Complements `fullstack-back`; it never replaces it.

## Pre-configuration (pin these)

- Rust **stable, edition 2024**; `axum 0.8.x` on **Tokio 1.x**; `serde`/`serde_json` for contracts; `sqlx` (compile-checked queries) or the repo's existing ORM for persistence; `thiserror` for domain/application errors.
- Route syntax is OpenAPI-style: `/{id}`, not `/:id` (Axum 0.8+).
- Gate: `cargo fmt --check` (format) · `cargo clippy --all-targets -- -D warnings` (lint) · `cargo test` (tests) · `cargo build --release` (build).

## Architecture mapping (domain-centric, rule `fullstack-back`)

- Workspace layout: `domain` crate (entities, value objects, rules — **no axum, no sqlx, no serde on behavior types**), `application` crate (use cases, port traits), `infrastructure` crate (sqlx repos, external clients), `api`/`bin` crate (routes, extractors, `main`).
- Axum extractors are the trust boundary: `Json<CreateOrder>` validates via serde before the handler runs — reject with a 422 shape, never parse `Body` by hand.
- Handlers are adapters: extract → call an application use case (via a trait) → map `Result` into a response. **No business logic in handlers**, no `axum::extract` types below the api crate.
- Error flow: `DomainError`/`AppError` (`thiserror`) → one `IntoResponse` impl at the api boundary → uniform JSON error shape; no `unwrap`/`expect` outside tests and truly infallible cases (say which and why).
- Traits point inward: the application crate owns the port (`OrderRepository`); the infrastructure crate implements it with sqlx; wiring only in `main`.

## Rust specifics

- `async` without blocking: no `std::fs` or CPU-bound work inside handlers — `tokio::task::spawn_blocking` for the latter; no `.lock()` across `.await` unless it's a documented async mutex.
- `sqlx::query!` (compile-checked) over string-built queries; transactions (`begin`/`commit`) for multi-write invariants.
- Newtypes for ids (`OrderId(u32)`) instead of raw primitives crossing layers — cheap at the boundary, impossible to mix up inside.
- `Clone` only where cheap (Arc/newtypes); references first, per rule `fullstack-back`.
- Tests: unit in `#[cfg(test)]` next to the code; integration with an in-memory/test DB behind the repository trait, per rule `fullstack-testing`.

## Readability (rule `fullstack-quality`)

- Handler functions read as a pipeline a human scans top to bottom; a maze of combinators (`and_then` chains deeper than the eye holds) is a finding — write the plain match.
- Generic only where it removes real duplication; a generic with one concrete use is ceremony.
