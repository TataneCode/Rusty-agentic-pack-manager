# Framework rule — Python backend (FastAPI)

Backend rule for the fullstack-harness when `backend_language = "python"`. The recommended backend framework is **FastAPI** (current `0.16x` line, on **Python 3.13/3.14**) — the de-facto default for typed Python APIs; Django/Django REST remains a valid choice when the repo already uses it (admin, ORM, batteries). Complements `fullstack-back`; it never replaces it.

## Pre-configuration (pin these)

- Python **3.13** (3.14 for new projects that control their runtime); `fastapi` + `uvicorn`; **SQLAlchemy 2.x** (or the repo's existing ORM) with **Alembic** migrations; **Pydantic v2** for contracts; `pytest` + `httpx` for tests.
- One dependency manager, the repo's (uv / Poetry / pip-tools) — never a second one.
- Gate: `ruff format --check .` (format) · `ruff check .` (lint) · `pytest` (tests) · the project's build/ packaging command (build).
- Type hints everywhere the change touches; `mypy` (or `pyright`) if the repo has it configured — strictness follows the repo, no unilateral tightening.

## Architecture mapping (domain-centric, rule `fullstack-back`)

- Package layout: `app/domain/` (entities, value objects, rules — **no fastapi, no sqlalchemy imports**), `app/application/` (use cases, repository protocols), `app/infrastructure/` (sqlalchemy models/repos, clients), `app/api/` (routers, dependencies, error mapping), `main.py` as the composition root.
- Pydantic models are the trust boundary: request/response schemas in `app/api/schemas.py`-style location, validation automatic — never hand-parse `request.json()`. Domain entities stay plain classes (or typed `dataclass`), **not** Pydantic models.
- SQLAlchemy models map the domain in `infrastructure`: no ORM base class or `Session` in `domain`/`application` — the repository protocol (a `Protocol` class) hides it; dependency injection via `Depends` at the api layer only.
- Handlers are routers: parse (automatic) → call a use case function → map the result. Business rules never live in a route function.
- Errors: domain raises typed exceptions (or returns `Result`); one exception handler at the api boundary maps them to a uniform JSON error shape — no `str(e)` to clients, no leaked stack traces.

## Python specifics

- `async` where I/O is concurrent; do not sprinkle `async` on CPU-bound or trivial paths — an `async` signature nobody awaits is ceremony.
- Alembic migrations checked in, reviewed like code; no `Base.metadata.create_all()` at startup.
- `enum` for closed sets, `NewType`/`Annotated` for ids crossing layers — not bare `int`s through three modules.
- Dependencies (`Depends`) stay leaf functions: auth, session, current user; no service locator.
- Tests: unit on domain/use cases with a fake repository; API contract tests via `httpx`/`TestClient` per rule `fullstack-testing` — one per endpoint contract, not per CRUD permutation.

## Readability (rule `fullstack-quality`)

- A function a reader scans top to bottom; no decorator stacks taller than the function; no `functools.partial` chains — the plain loop wins (per rule `fullstack-back`).
- No speculative `Protocol`/`ABC` with one implementation; extract at the stable third.
