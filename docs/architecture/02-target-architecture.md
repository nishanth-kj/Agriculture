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
        API["Rust API — Actix Web\n/v1/*  auth, RBAC, validation"]
    end

    subgraph Core["Rust services (same binary, separate modules)"]
        DOM["Domain modules\nfarms, plots, seasons, tasks,\nsoil, inventory, finance"]
        JOBS["Job service\nsubmit / status / result"]
        SCHED["Scheduler\nleader-elected via PG advisory lock"]
        AIGW["AI gateway client\ntimeouts, capacity limiter"]
    end

    PG[("PostgreSQL\nsource of truth:\ndomain, jobs, schedules, audit")]
    REDIS[("Redis — optional\ncache, queue, rate-limit")]

    subgraph Internal["Internal network only"]
        DJ["Django AI/ML service\n/internal/v1/infer/*"]
        WRK["Django workers\n(consume queue)"]
        LLM["Gemini / local models"]
    end

    WEB --> API
    AND --> API
    API --> DOM --> PG
    API --> JOBS --> PG
    SCHED --> PG
    SCHED --> JOBS
    JOBS -. "enqueue when Redis healthy" .-> REDIS
    REDIS -. consume .-> WRK
    JOBS -->|"sync fallback\n(bounded)"| AIGW --> DJ
    WRK --> PG
    DJ --> LLM
    WRK --> LLM
    API -. cache .-> REDIS
```

## 2. Boundaries and data ownership

| Component | Owns | Exposes | Must not |
|---|---|---|---|
| Rust API | All domain tables, `job`, `job_attempt`, `schedule`, `schedule_run`, `audit_log`, schema migrations | Public `/v1` REST + OpenAPI | Run CPU/GPU inference |
| Django AI | Model artifacts, model registry metadata, inference code, prompts | `/internal/v1/*` (service-token auth, internal network only) | Own domain data; write any table except `job_result` rows for jobs it was handed |
| Next.js | UI state only | Pages | Talk to PostgreSQL, Django, or LLM providers directly |
| Android | Local offline store + sync queue | — | Talk to anything but `/v1` |
| Redis | Nothing durable | Cache / queue / rate-limit counters | Be the only copy of any job or schedule |

## 3. Request flows

**Synchronous domain call** — client → Rust (authn → authz → validate) → PostgreSQL → response.

**AI job** (e.g. soil fertility, pest diagnosis):

1. `POST /v1/jobs` with `Idempotency-Key`. Rust validates, checks RBAC and writes `job(status=queued)` to PG.
2. If Redis is healthy **and** the job type is async-eligible → push job id to the queue, return `202 {job_id}`.
3. Otherwise → if the type allows sync fallback and the capacity limiter has a slot → call Django `/internal/v1/infer/{type}` with a deadline, store the result, return `200 {job}`.
4. Otherwise → `503` with `Retry-After` and the persisted `job_id` (state `deferred`). The reconciler re-dispatches deferred jobs when the queue recovers. Nothing is dropped.
5. Clients poll `GET /v1/jobs/{id}` (or receive a notification). Results are the same shape whether they came from async or sync execution.

**Scheduled work** — one Rust instance holds a PostgreSQL advisory lock as scheduler leader; due `schedule` rows become `job` rows with a deterministic idempotency key `(schedule_id, fire_time)`, so duplicates are impossible across instances.

## 4. Redis degraded mode

| Concern | Redis up | Redis down |
|---|---|---|
| Cache read | hit/miss | always miss (no error) |
| Cache write | write with TTL | no-op |
| Job dispatch | enqueue | bounded sync fallback or `deferred` + 503 |
| Rate limit | Redis counters | in-process token bucket (per instance) |
| Scheduler | unaffected (PG) | unaffected (PG) |

Config: `REDIS_URL` (unset ⇒ disabled), `REDIS_MODE=disabled|optional|required`, `JOB_SYNC_FALLBACK=true`, `AI_SYNC_MAX_CONCURRENCY`, `AI_SYNC_TIMEOUT_MS`. Health is probed with a circuit breaker so a flapping Redis does not add latency to every request.

## 5. Roles

Implemented as farm/organization-scoped grants (see [ADR-0002](adr/0002-authn-authz.md)):
`org_admin`, `farm_owner`, `farm_manager`, `field_worker`, `agronomist`, plus the global
`platform_support` and machine `service` identities. Every query on farm data is filtered by the
caller's grants in the repository layer, not only by the route.
