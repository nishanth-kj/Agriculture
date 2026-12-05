# Migration Plan

> Status: **Proposed** — part of [#35](https://github.com/nishanth-kj/Agriculture/issues/35). Strategy: [ADR-0008](adr/0008-incremental-migration.md).

## Dependency graph

```mermaid
flowchart LR
    P0["P0 Audit + ADRs\n#35"] --> P1["P1 Foundation\nRust skeleton, compose, CI\n#36 #46 #44"]
    P0 --> P0b["P0b Critical security fixes\n(existing code)"]
    P1 --> P2["P2 Schema baseline\n#38"]
    P2 --> P3["P3 Auth + RBAC\n#37"]
    P3 --> P4["P4 Domain APIs\n#39"]
    P1 --> P5["P5 Django internal AI\n#41"]
    P2 --> P6["P6 Jobs + fallback\n#40"]
    P5 --> P6
    P6 --> P7["P7 Scheduler\n#42"]
    P4 --> P8["P8 Web + Android on /api/v1\n#43"]
    P6 --> P8
    P8 --> P9["P9 Farmer features\n#49"]
    P8 --> P10["P10 Cutover + acceptance\n#48 #50"]
    P1 -.-> T["Tests, docs, observability\n#45 #47 #44 — every phase"]
```

## Phases

| Phase | Status | Scope | Exit gate | Rollback |
| --- | --- | --- | --- | --- |
| **P0b** | ✅ SEC-01/02 + SEC-04…10 fixed | Fix SEC-01…SEC-06 in the current code ([04-backlog.md](04-backlog.md)) | Each fix has a regression test | Revert commit |
| **P1** | ✅ (compose/CI first run pending) | Move Django to `ai/`; Rust crate in `api/` with the Post-Board layout: config, Diesel pool, `/health/*`, problem+json errors, OpenAPI, `agriculture-api worker` command; compose using the host PostgreSQL; GitHub Actions CI (Postgres service container) for all services | `docker compose up` green; CI green on PR | Nothing consumes it yet |
| **P2** | ✅ schema gate in CI | Diesel baseline migration identical to Drizzle schema; remove migrate/seed from `postinstall` | Schema diff empty vs. Drizzle-migrated DB | Drizzle remains runnable |
| **P3** | ✅ (org layer and refresh tokens deferred) | `/api/v1/auth/*`, `/api/v1/me`, org/farm/membership tables, Argon2id with bcrypt upgrade, audit log; Next.js auth routes proxy to Rust | Login parity tests; role matrix tests (cross-farm denial) | Flag `AUTH_BACKEND=next` |
| **P4** | ✅ Rust endpoints; Next proxies behind RUST_API_URL | Farms, plots, inventory, soil tests, workers, dashboards in Rust; Next.js handlers become proxies | Contract tests per endpoint; no unscoped queries (lint + test) | Per-route proxy flag |
| **P5** | ✅ | Django `/internal/v1/infer/*`, service auth, schema contracts, remove forms/GPT-2/unused deps, move Gemini calls from Next.js | Golden-output tests per task; image size reduced | Keep old public routes until P8 |
| **P6** | ✅ | `jobs` table, `FOR UPDATE SKIP LOCKED` workers, leases + heartbeat + sweeper, bounded `?wait=true` | Concurrency test: N workers, zero duplicate executions; worker killed mid-job is recovered | Stop `agriculture-api worker`; jobs wait as `PENDING` |
| **P7** | ✅ | Scheduler + first reminders | Two replicas never double-fire (test) | Disable schedules |
| **P8** | 🟡 web proxy + typed client; Android API layer | Web calls `/api/v1` via generated typed client; Android native client (Kotlin) on `/api/v1` | E2E farmer journeys green on web + Android | Re-enable proxies |
| **P9** | 🟡 roadmap + discovery plan | Farmer features prioritized in #49 | Per-feature acceptance in #49 | Feature flags |
| **P10** | ⬜ needs production go-ahead | Remove Next.js handlers, close public Django, release process | Global DoD in #34 | Previous release images |

## Risks

| Risk | Mitigation |
| --- | --- |
| Behaviour drift while porting | Parity/contract tests written **before** porting each endpoint |
| Data loss during role/farm remodel | Expand/contract migrations; dry-run on a prod snapshot; backups verified (#46) |
| Gemini cost/latency under sync fallback | Concurrency + timeout limits; cache by input hash |
| ML models are weakly grounded (e.g. crop model ignores rainfall/temperature) | Surface `limitations[]`; review models in #41 before promoting results in UI |
| Scope creep from farmer feature list | #49 requires workflow validation before build |
