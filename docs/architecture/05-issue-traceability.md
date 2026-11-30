# Sub-Issue Traceability

> Maps every workstream issue of epic [#34](https://github.com/nishanth-kj/Agriculture/issues/34) to its
> migration phase ([03-migration-plan.md](03-migration-plan.md)), its status on branch
> `epic/34-platform-modernization`, and any deliberate deviation from the issue text.
> Status reflects code that exists and was verified, not plans. Updated 2026-11-30.

## Project-wide deviations from the issue text

These decisions were made by the project owner and override wording in several issues.

| Issue text says | Decision | Why | Affects |
| --- | --- | --- | --- |
| Redis queue/cache, optional, with sync Django fallback | **No Redis.** PostgreSQL `FOR UPDATE SKIP LOCKED` queue, as in the Post-Board project ([ADR-0005](adr/0005-async-jobs-redis-optional.md)) | Removes a service; "core works without Redis" holds trivially | #40, #41, #42, #44, #45, #46, #50 |
| SQLx for data access | **Diesel 2 + r2d2**, as in Post-Board ([ADR-0003](adr/0003-postgres-ownership-migrations.md)) | One stack across the owner's Rust projects | #38 |
| Rust service location unspecified | Rust API in `api/`; Django moved to `ai/` (Post-Board layout) | Same layout as Post-Board | all |
| Compose runs PostgreSQL | Local dev uses the **PostgreSQL installed on the machine**; CI uses a Postgres service container | Owner preference | #46 |

How Redis-specific acceptance criteria are interpreted:

- "Redis-disabled mode works" → the only mode; covered by every test.
- "Redis-enabled mode queues work" → the PostgreSQL queue queues work.
- "Sync Django fallback when the queue is unavailable" → `?wait=true` bounded inline execution plus
  `202` + `PENDING` when no capacity is available; jobs are never dropped.
- "Redis restart / reconnect" tests → replaced by worker-crash and lease-expiry recovery tests.

## Status legend

✅ done and verified · 🟡 partially done · ⬜ not started

## Matrix

| Issue | Workstream | Phase | Status | Done on this branch | Remaining |
| --- | --- | --- | --- | --- | --- |
| [#35](https://github.com/nishanth-kj/Agriculture/issues/35) | Architecture audit, ADRs, blueprint | P0 | 🟡 | Source-linked inventory, target design, ADR-0001…0008, migration plan, backlog, this matrix | ADRs reviewed and moved to Accepted |
| [#36](https://github.com/nishanth-kj/Agriculture/issues/36) | Rust Actix API foundation | P1 | 🟡 | See [#36 checklist](#36-rust-actix-api-foundation) | CI first green run on GitHub; `docker compose up` verified |
| [#37](https://github.com/nishanth-kj/Agriculture/issues/37) | Authentication, authorization, security | P3 (+P0b) | 🟡 | Design in ADR-0002. Fixed in legacy code: admin check on workers (SEC-01), owner-scoped stock (SEC-02). Restrictive CORS + `nosniff`/`DENY`/`no-referrer` headers in Rust API | Rust auth, RBAC, rate limiting, internal service auth, threat model |
| [#38](https://github.com/nishanth-kj/Agriculture/issues/38) | PostgreSQL schema, migrations, repositories | P2 | 🟡 | Diesel embedded migrations run on startup and via `worker-service migrate`; verified idempotent on local PostgreSQL 18 | Drizzle baseline migration, repositories + tests, remove `postinstall` migrate/seed |
| [#39](https://github.com/nishanth-kj/Agriculture/issues/39) | Core domain APIs in Rust | P4 | ⬜ | Parity map in [01-current-state.md §6](01-current-state.md#6-feature-parity-map-legacy--target) | All domain endpoints |
| [#40](https://github.com/nishanth-kj/Agriculture/issues/40) | Durable job platform | P6 | ⬜ | Design in ADR-0005 (PostgreSQL queue); `worker-service` binary exists | `jobs` table, workers, leases, retries, job APIs, tests |
| [#41](https://github.com/nishanth-kj/Agriculture/issues/41) | Django internal AI service | P5 | 🟡 | Design in ADR-0004. Fixed crop-yield model path casing (BUG-01). Service moved to `ai/` | Internal endpoints, service auth, contracts, model metadata, remove legacy deps |
| [#42](https://github.com/nishanth-kj/Agriculture/issues/42) | Rust durable scheduler | P7 | ⬜ | Design in ADR-0006 | Implementation and tests |
| [#43](https://github.com/nishanth-kj/Agriculture/issues/43) | Next.js + Android on typed contracts | P8 | ⬜ | OpenAPI document generated from Rust code at `/api/v1/openapi.json` | Typed clients, migrate calls, job UX, Android native client |
| [#44](https://github.com/nishanth-kj/Agriculture/issues/44) | Observability | every phase | 🟡 | JSON structured logs (`tracing`), per-request `x-request-id`, liveness vs readiness | Metrics, tracing across services, dashboards, alerts, redaction policy |
| [#45](https://github.com/nishanth-kj/Agriculture/issues/45) | Test strategy and quality gates | every phase | 🟡 | 20 Rust tests (unit + HTTP integration); CI workflow with fmt/clippy/test/smoke | Test matrix doc, web/Django tests, E2E, load tests, security scans |
| [#46](https://github.com/nishanth-kj/Agriculture/issues/46) | Docker, CI/CD, deployment, backups | P1 → P10 | 🟡 | Multi-stage non-root Rust image with healthcheck; compose (api, worker, ai, web) on host PostgreSQL; CI workflow | Verify compose and image builds; CD; backup/restore; Render root dir → `ai/` |
| [#47](https://github.com/nishanth-kj/Agriculture/issues/47) | Documentation | every phase | 🟡 | Architecture docs, ADRs, `api/README.md`, root README updated for new layout | Polished README, API guide, runbooks, AI model docs, farmer guides, release docs |
| [#48](https://github.com/nishanth-kj/Agriculture/issues/48) | Migration, rollout, acceptance | P10 | ⬜ | Strategy in ADR-0008, phases in migration plan | Execution |
| [#49](https://github.com/nishanth-kj/Agriculture/issues/49) | Farmer-first product roadmap | P9 | ⬜ | — | Workflow discovery before building features |
| [#50](https://github.com/nishanth-kj/Agriculture/issues/50) | Release lifecycle | P10 | ⬜ | — | Versioning, environments, gates, checklists, Android signing |

## Per-issue acceptance criteria (in-progress issues)

### #36 Rust Actix API foundation

| Criterion | Status | Evidence |
| --- | --- | --- |
| Clean clone builds with documented steps | ✅ | [api/README.md](../../api/README.md); `cargo build` from scratch after `cargo clean` |
| Environment-driven config validates required values | ✅ | [api/src/config.rs](../../api/src/config.rs); missing `DATABASE_URL` exits with an error (tested) |
| Health and readiness endpoints work | ✅ | `/health/live`, `/health/ready` → 503 when PostgreSQL is down (tested, and verified on local PG 18) |
| Versioned routing and standard error responses | ✅ | `/api/v1/*`; RFC 9457 problem+json for handler, extractor and 404 errors (tested) |
| Example route with validation and tests | ✅ | `GET /api/v1/reference/crops` with validated `search`/`limit`/`offset` (unit + HTTP tests) |
| Graceful shutdown and structured logs | 🟡 | JSON logs with `request_id` verified; 30 s `shutdown_timeout` configured but SIGTERM drain not yet exercised (Windows `taskkill` sends no Ctrl-C) |
| No secrets committed | ✅ | `api/.env` git-ignored; `.env.example` uses a `<password>` placeholder |
| Rust fmt, lint, tests pass in CI | 🟡 | Pass locally; workflow in [.github/workflows/ci.yml](../../.github/workflows/ci.yml) not yet run on GitHub |
| Deviation: logging | — | Uses `tracing` (JSON) instead of Post-Board's `env_logger`, because #36 requires structured logs and request IDs |
