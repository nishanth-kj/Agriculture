# ADR-0005: Durable jobs on a PostgreSQL queue (no Redis)

- Status: Proposed
- Date: 2026-11-30
- Issues: #40

## Context

All inference runs inline in HTTP requests today (gunicorn timeout 300 s). The epic requires that
Redis never be needed for correctness and that work is never lost silently. The in-house Post-Board
project already runs a production queue on PostgreSQL `FOR UPDATE SKIP LOCKED` with no broker.

## Decision

- **No Redis.** The job queue, leases, retries and schedules all live in PostgreSQL, following the
  Post-Board queue engine. This meets the epic's "Redis optional" requirement in its strongest form:
  there is no Redis to fail. Caching, if needed later, is in-process with a TTL.
- Table `jobs`: id, queue, status, payload, priority, scheduled_at, idempotency_key (unique),
  farm_id (tenant), worker_id, lease_expires_at, heartbeat_at, attempts, max_attempts,
  backoff_seconds, last_error, result, completed_at, timestamps.
- States: `PENDING → LEASED → COMPLETED | FAILED`, and `DEAD` after `max_attempts`.
- Claiming: a short transaction `SELECT ... WHERE status='PENDING' AND scheduled_at <= now()
  ORDER BY priority DESC, scheduled_at FOR UPDATE SKIP LOCKED LIMIT n`, then set `LEASED` with a lease
  expiry. Django inference is called **outside** that transaction.
- Workers heartbeat while running. A sweeper returns jobs with expired leases to `PENDING`.
- Retries use exponential backoff with jitter; after `max_attempts` the job moves to `DEAD`, visible to admins.
- Idempotency: `POST /api/v1/jobs` takes `Idempotency-Key`. Repeating a pending, leased or completed key
  returns the existing job.
- **Sync path:** job types marked `sync_allowed` (for example a single soil-fertility prediction) may
  run inline when the caller asks for `?wait=true`, bounded by `AI_SYNC_MAX_CONCURRENCY` and
  `AI_SYNC_TIMEOUT_MS`. Inline runs still create the `jobs` row, so both paths return the same shape.
  When the limiter is full the API returns `202` with the queued job instead of failing.

## Alternatives considered

- **Redis Streams with a PostgreSQL fallback**: two dispatch paths to build and test, for no
  correctness gain at this scale.
- **Celery or RQ**: Python-centric, requires a broker, and hides job state from Rust.

## Consequences

- One fewer service to run, secure, back up and monitor.
- Queue throughput is bounded by PostgreSQL; fine for farm-scale workloads. Revisit if job volume
  exceeds a few hundred per second.
