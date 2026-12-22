# Rules — Domain layer (`src/domain/`)

## Scope

Entities (`Pack`, `PackItem`), value objects (`PackName`, `PackVersion`, `CliId`, `PackItemKind`), domain errors, business invariants.

## Rules

1. **Pure Rust, zero external crates** — no dependencies, not even `serde`. The domain compiles standalone.
2. **Errors: manual `Display` + `std::error::Error`** — `DomainError` for invariant violations, implemented without `thiserror` (rule 1 keeps the domain dependency-free). Never a bare `String` nor `anyhow`.
3. **Mutable `pub` entity fields are allowed when constructors validate invariants** —
   `Pack::new` rejects an empty CLI list and `PackItem::new` rejects an empty
   source. When a state change can break an invariant, it goes through a named
   method that preserves it; direct field mutation is for invariant-free changes.
4. **Validating constructors** — every entity or value object constructor validates its invariants (e.g. `PackName` rejects uppercase) and returns `Result<T, DomainError>` when the invariant can be violated.
5. **No I/O** — no network, file, or clock operations. The domain is deterministic.
6. **No application logic** — no orchestration, no DTOs (DTOs live in the application layer).
7. **Co-located tests** in `#[cfg(test)]` in each file, no mocks (the layer is pure).

## Forbidden anti-patterns

- Importing anything from `src/application`, `src/infrastructure` or `src/presentation`.
- Adding an external dependency to this layer.
- Mutable `pub` fields on value objects or on entities without validating constructors.
- `unwrap()`/`expect()` outside tests.
