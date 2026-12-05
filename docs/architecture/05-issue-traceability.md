# Sub-Issue Traceability

> Maps every workstream issue of epic [#34](https://github.com/nishanth-kj/Agriculture/issues/34)
> to its migration phase ([03-migration-plan.md](03-migration-plan.md)), its status on
> branch `epic/34-platform-modernization`, and any deliberate deviation from the issue
> text. Status reflects code that exists **and was verified**, not plans. Updated
> 2026-11-30.

## Project-wide deviations from the issue text

These decisions were made by the project owner and override wording in several issues.

| Issue text says | Decision | Why | Affects |
| --- | --- | --- | --- |
| Redis queue/cache, optional, with sync Django fallback | **No Redis.** PostgreSQL `FOR UPDATE SKIP LOCKED` queue, as in the Post-Board project ([ADR-0005](adr/0005-async-jobs-redis-optional.md)) | Removes a service; "core works without Redis" holds trivially | #40, #41, #42, #44, #45, #46, #50 |
| SQLx for data access | **Diesel 2 + r2d2**, as in Post-Board ([ADR-0003](adr/0003-postgres-ownership-migrations.md)) | One stack across the owner's Rust projects | #38 |
| Rust service location unspecified | Rust API in `api/`; Django moved to `ai/` (Post-Board layout) | Same layout as Post-Board | all |
| Compose runs PostgreSQL | Local development uses the **PostgreSQL installed on the machine**; CI uses a Postgres service container | Owner preference | #46 |
| Organization → farm → plot tenancy; short-lived tokens with refresh | Farm tenancy; revocable 7-day HS256 tokens compatible with legacy routes | Strangler compatibility; see ADR-0002 implementation notes | #37 |

How Redis-specific acceptance criteria are interpreted:

- "Redis-disabled mode works" → it is the only mode, and every test covers it.
- "Redis-enabled mode queues work" → the PostgreSQL queue works (concurrency test).
- "Sync Django fallback when the queue is unavailable" → bounded `?wait=true` inline
  execution, falling back to `202` + `PENDING`; jobs are never dropped (tested).
- "Redis restart / reconnect" tests → replaced by worker-crash and lease-expiry recovery
  tests.

## Status legend

✅ done and verified · 🟡 done, with listed parts pending · ⬜ not started

## Matrix

| Issue | Workstream | Phase | Status | Evidence | Remaining |
| --- | --- | --- | --- | --- | --- |
| [#35](https://github.com/nishanth-kj/Agriculture/issues/35) | Architecture audit, ADRs, blueprint | P0 | 🟡 | Docs 01–09, ADR-0001…0008 with implementation notes | ADR review and move to Accepted (owner) |
| [#36](https://github.com/nishanth-kj/Agriculture/issues/36) | Rust Actix API foundation | P1 | 🟡 | [#36 checklist](#36-rust-actix-api-foundation) | First green CI run on GitHub; `docker compose up` |
| [#37](https://github.com/nishanth-kj/Agriculture/issues/37) | Auth, authorization, security | P3 + P0b | ✅ | Register, login, logout and revocation; Argon2id with bcrypt upgrade; rate limiting; farm role matrix; audit log; service-token internal auth; SEC-01…10 ([04](04-backlog.md)); threat model ([06](06-threat-model.md)); tests in `api_test.rs` | Short-lived and refresh tokens and an org layer after P10 (documented deviations); rotate the data.gov.in key |
| [#38](https://github.com/nishanth-kj/Agriculture/issues/38) | Schema, migrations, repositories | P2 | ✅ | Baseline equal to Drizzle (plain SQL in `api/migrations/`); expand-only migrations with backfill; Diesel `table!` for every table (one entity file each); `postinstall` migrate/seed removed | — |
| [#39](https://github.com/nishanth-kj/Agriculture/issues/39) | Core domain APIs in Rust | P4 | ✅ | Farms, members, inventory, soil tests, crop predictions, dashboards, admin workers and dashboard, audit log; OpenAPI; integration tests incl. cross-farm isolation | Plots, seasons and finance wait for roadmap discovery ([roadmap.md](../roadmap.md)) |
| [#40](https://github.com/nishanth-kj/Agriculture/issues/40) | Durable job platform | P6 | ✅ | `jobs` table, `SKIP LOCKED` claims, heartbeat leases, fenced completion, backoff, dead letter, sweeper, idempotency keys, bounded `?wait=true`, drain on shutdown; `queue_test.rs` (60 jobs × 8 claimers with zero duplicates; lease recovery; drain) | — |
| [#41](https://github.com/nishanth-kj/Agriculture/issues/41) | Django internal AI service | P5 | ✅ | `/internal/v1/*` with fail-closed service token; strict contracts ([contract](../contracts/ai-internal-v1.md)); model metadata; GPT-2 and unused dependencies removed; Gemini moved here; checksummed artifacts; 15 tests; live Rust → Django → model run; legacy public routes, templates and unused models removed; no database | — |
| [#42](https://github.com/nishanth-kj/Agriculture/issues/42) | Rust durable scheduler | P7 | ✅ | Cron schedules per farm, `schedule_runs` primary key against double fire, advisory lock, misfire policy, reminder → notifications; test with two concurrent schedulers | More schedulable job types as features need them |
| [#43](https://github.com/nishanth-kj/Agriculture/issues/43) | Web + Android on typed contracts | P8 | 🟡 | Generated TS types (CI drift check), typed client, strangler proxy for 10 handlers behind `RUST_API_URL`; Android native API client and idempotent offline outbox (JVM tests; live run against the API) | Native Android screens; web pages calling `/api/v1` directly; admin worker pages through the proxy |
| [#44](https://github.com/nishanth-kj/Agriculture/issues/44) | Observability | every phase | ✅ | JSON access logs with `request_id`, job spans, `/metrics` with queue gauges, alert rules with runbooks, redaction policy; W3C trace context across web → API → AI; HTTP and AI latency histograms ([08](08-observability.md)) | OTLP export when a collector is deployed |
| [#45](https://github.com/nishanth-kj/Agriculture/issues/45) | Test strategy and quality gates | every phase | 🟡 | Test matrix ([07](07-test-strategy.md)): 64 Rust, 15 Django, 5 web, 4 Android tests; schema and contract gates; load test with budgets; blocking dependency audit (Rust, npm production, Python: 0 advisories, nothing ignored) | Browser E2E (Playwright) |
| [#46](https://github.com/nishanth-kj/Agriculture/issues/46) | Docker, CI/CD, deployment, backups | P1 → P10 | 🟡 | Non-root images with healthchecks; compose on host PostgreSQL; CI for all codebases; tag-driven release workflow to GHCR; deploy runbook | Verify compose and image builds (Docker not running locally); set the Render root directory to `ai/` |
| [#47](https://github.com/nishanth-kj/Agriculture/issues/47) | Documentation | every phase | ✅ | README, [API guide](../api.md), [runbooks](../runbooks), [AI models](../ai-models.md), [farmer guide](../farmer-guide.md), [release](../release.md), CHANGELOG | Translate the farmer guide (roadmap theme 2) |
| [#48](https://github.com/nishanth-kj/Agriculture/issues/48) | Migration, rollout, acceptance | P10 | 🟡 | Staged rollout with one-switch rollbacks, farmer acceptance journeys, definition-of-done table ([09](09-rollout-and-acceptance.md)) | Execute stages 3–5 in production (owner go-ahead) |
| [#49](https://github.com/nishanth-kj/Agriculture/issues/49) | Farmer-first product roadmap | P9 | 🟡 | Personas, discovery method, 8 candidate themes with success metrics and guardrails ([roadmap.md](../roadmap.md)) | Run discovery with farmers (cannot be done in code) |
| [#50](https://github.com/nishanth-kj/Agriculture/issues/50) | Release lifecycle | P10 | ✅ | SemVer policy, environments, checklist, hotfix flow, Android signing ([release.md](../release.md)); release workflow; CHANGELOG | First tagged release |

## Per-issue acceptance criteria

### #36 Rust Actix API foundation

| Criterion | Status | Evidence |
| --- | --- | --- |
| Clean clone builds with documented steps | ✅ | [api/README.md](../../api/README.md); `cargo build` from scratch after `cargo clean` |
| Environment-driven config validates required values | ✅ | [api/src/config/](../../api/src/config/mod.rs); missing `DATABASE_URL` or `JWT_SECRET` exits (tested) |
| Health and readiness endpoints work | ✅ | `/health/live`, `/health/ready` → 503 when PostgreSQL is down (tested, and verified on local PG 18) |
| Versioned routing and standard error responses | ✅ | `/api/v1/*`; RFC 9457 problem+json for handler, extractor and 404 errors (tested) |
| Example route with validation and tests | ✅ | `GET /api/v1/reference/crops` and every domain route (unit and HTTP tests) |
| Graceful shutdown and structured logs | 🟡 | JSON access logs with `request_id` verified; 30 s `shutdown_timeout` and worker drain (drain covered by `queue_test.rs`); SIGTERM on the HTTP server not exercised on Windows |
| No secrets committed | ✅ | `.env` files git-ignored; examples use placeholders; scripts never echo credentials |
| Rust fmt, lint, tests pass in CI | 🟡 | Pass locally (64 tests against PostgreSQL 18); the workflow has not yet run on GitHub |

### #40 Durable job platform (selected criteria)

| Criterion | Evidence |
| --- | --- |
| No job executed twice under concurrent workers | `concurrent_claims_never_hand_out_a_job_twice` (60 jobs, 8 claimers) |
| Worker crash mid-job is recovered | `expired_lease_is_recovered_and_old_owner_is_fenced_out` |
| Retries with backoff, then dead letter | `retries_back_off_then_dead_letter` |
| Idempotent submission | `jobs_inline_async_idempotent_and_failures` (same key returns the same job; different body returns 409) |
| Inline execution with fallback | same test: retryable AI error with `?wait=true` → `202 PENDING` |
| Graceful drain | `worker_runtime_processes_queue_and_drains_on_shutdown` |
| End-to-end with the real AI service | Verified 2026-11-30: worker → Django → crop model → `COMPLETED` |
