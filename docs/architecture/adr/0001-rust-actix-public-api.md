# ADR-0001: Rust + Actix Web is the single public API

- Status: Proposed
- Date: 2026-11-30
- Issues: #34, #35, #36

## Context

Business logic lives in two places today: Next.js route handlers (auth, users, inventory, soil
records, Gemini calls) and Django (ML inference, Gemini calls). Android is a WebView and inherits
whatever the web does. There is no single place to enforce authorization or API contracts.

## Decision

- A new Rust service in `api/` (Actix Web 4, Tokio, Diesel 2 + r2d2 on PostgreSQL) is the **only** public
  API, versioned under `/api/v1` and documented with OpenAPI generated from code (`utoipa`). The Django
  service moves from `api/` to `ai/`.
- The crate follows the layout of the in-house Post-Board project: `config.rs`, `db.rs`, `constants/`,
  `controllers/` (one `configure` fn per resource), `services/`, `models/{dtos,entities}`, `utils/`,
  `schema.rs` (role enums in `constants/`, the `AuthUser` extractor in `utils/`), plus two binaries: `agriculture-api` (HTTP) and `worker-service`
  (queue workers and scheduler).
- Next.js route handlers shrink to zero over the migration; the web app becomes a UI client.
- Django becomes internal-only ([ADR-0004](0004-django-internal-ai-service.md)).
- Errors use RFC 9457 `application/problem+json`; lists use cursor pagination; mutations accept
  `Idempotency-Key`. Standard HTTP verbs replace the current "everything is POST" convention.

## Alternatives considered

- **Keep Next.js as the backend.** Lowest effort, but it couples UI deploys to business logic and gives
  Android no first-class API.
- **Make Django the main API.** Mature ORM and admin, but it mixes heavy ML dependencies (TensorFlow,
  torch) into request-path code and has already hit memory limits on Render.
- **Axum instead of Actix.** Equally viable; Actix is chosen because the epic specifies it.

## Consequences

- One more language in the repo; CI must build and test Rust.
- Rust owns migrations; Drizzle migrations are frozen and imported as the baseline ([ADR-0003](0003-postgres-ownership-migrations.md)).
- The response envelope changes for clients, so a compatibility period is needed ([ADR-0008](0008-incremental-migration.md)).
