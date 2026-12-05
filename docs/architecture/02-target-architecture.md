# Target Architecture

> Status: **Proposed** — part of [#35](https://github.com/nishanth-kj/Agriculture/issues/35). Decisions are recorded in [adr/](adr/).

## 1. Diagram

```mermaid
flowchart LR
    subgraph Clients
        WEB["Next.js web\n(UI only)"]
        AND["Android app\n(native, offline-capable)"]
    end

    subgraph Public["Public ingress"]
        API["Rust API — Actix Web\n/api/v1/*  auth, RBAC, validation"]
    end

    subgraph Core["api/ — Rust crate (agriculture-api binary)"]
        DOM["Domain services\nfarms, plots, seasons, tasks,\nsoil, inventory, finance"]
        JOBS["JobQueueService\nenqueue / status / result"]
    end

    subgraph Workers["api/ — agriculture-api worker (scalable)"]
        WRK["AI job workers\nFOR UPDATE SKIP LOCKED"]
        SCHED["Scheduler + lease sweeper\nleader via PG advisory lock"]
    end

    PG[("PostgreSQL\nsource of truth:\ndomain, jobs, schedules, audit")]

    subgraph Internal["ai/ — internal network only"]
        DJ["Django AI/ML service\n/internal/v1/infer/*"]
        LLM["Gemini / local models"]
    end

    WEB --> API
    AND --> API
    API --> DOM --> PG
    API --> JOBS --> PG
    WRK -->|claim lease| PG
    SCHED --> PG
    WRK -->|"HTTP, outside DB txn"| DJ
    JOBS -->|"?wait=true, bounded"| DJ
    DJ --> LLM
```

The crate layout: `config/` (settings), `constants/` (enums), `controllers/`, `exceptions/`,
`models/{database,request,response}` (one file per table / request / response), `services/`
(one trait per service) with `services/impl/` (implementations), `template/` and `utils/`
(db pool, migrations, job queue, pagination, `AuthUser` extractor). `src/` holds only `lib.rs`
and `main.rs` besides these folders; `main.rs` dispatches `serve`, `worker`, `migrate` and
`create-admin`.

## 2. Boundaries and data ownership

| Component | Owns | Exposes | Must not |
|---|---|---|---|
| Rust API + workers (`api/`) | All domain tables, `jobs`, `schedules`, `schedule_runs`, `audit_logs`, schema migrations | Public `/api/v1` REST + OpenAPI | Run CPU/GPU inference |
| Django AI (`ai/`) | Model artifacts, model metadata, inference code, prompts | `/internal/v1/*` (service-token auth, internal network only) | Own or write domain data (it is stateless; Rust stores results) |
| Next.js (`web/`) | UI state only | Pages | Talk to PostgreSQL, Django, or LLM providers directly |
| Android (`android/`), iOS (`ios/`) | Local offline store + sync queue | — | Talk to anything but `/api/v1` |

## 3. Request flows

**Synchronous domain call** — client → Rust (authn → authz → validate) → PostgreSQL → response.

**AI job** (e.g. soil fertility, pest diagnosis):

1. `POST /api/v1/jobs` with `Idempotency-Key`. Rust validates, checks RBAC and inserts `jobs(status=PENDING)`.
2. Default: return `202 {job}`. A `agriculture-api worker` instance claims it with `FOR UPDATE SKIP LOCKED`,
   calls Django outside the transaction, heartbeats, and stores the result (`COMPLETED`) or schedules a
   retry with backoff (`DEAD` after `max_attempts`).
3. `?wait=true` on a `sync_allowed` type: if the in-process limiter has a slot, the API leases the job
   itself, calls Django with a deadline and returns `200 {job}` with the result. If the limiter is full,
   it falls back to step 2 (`202`). Nothing is dropped.
4. Clients poll `GET /api/v1/jobs/{id}`. Results have the same shape whichever path ran them.

**Scheduled work** — one worker holds a PostgreSQL advisory lock as scheduler leader. Due `schedules`
become `jobs` with the deterministic idempotency key `(schedule_id, fire_time)`, so duplicates are
impossible across instances. The same worker sweeps expired leases back to `PENDING`.

## 4. No Redis

PostgreSQL is the queue ([ADR-0005](adr/0005-async-jobs-redis-optional.md)), so there is no broker to
degrade. Rate limiting uses an in-process token bucket per instance; caching, where needed, is
in-process with a TTL and never the source of truth.

Config: `DATABASE_URL`, `WORKER_CONCURRENCY`, `POLL_INTERVAL_MS`, `HEARTBEAT_INTERVAL_MS`,
`LEASE_DURATION_SECONDS`, `AI_SERVICE_URL`, `AI_SERVICE_TOKEN`, `AI_SYNC_MAX_CONCURRENCY`, `AI_SYNC_TIMEOUT_MS`.

## 5. Roles

Implemented as farm/organization-scoped grants (see [ADR-0002](adr/0002-authn-authz.md)):
`org_admin`, `farm_owner`, `farm_manager`, `field_worker`, `agronomist`, plus the global
`platform_support` and machine `service` identities. Every query on farm data is filtered by the
caller's grants in the repository layer, not only by the route.
