# ADR-0005: Durable jobs with optional Redis and synchronous fallback

- Status: Proposed
- Date: 2026-11-30
- Issues: #40

## Context
All inference runs inline in HTTP requests today (gunicorn timeout 300 s). The epic requires Redis to
be optional and work never to be lost silently.

## Decision
- PostgreSQL tables `job` (id, type, payload, status, idempotency_key unique per actor, attempts,
  deadline, result, error, timestamps) and `job_attempt`.
- States: `queued → running → succeeded | failed | dead`, plus `deferred` (accepted but not yet dispatchable).
- Redis Streams with a consumer group carry only job ids. Workers load the payload from PostgreSQL and
  claim the job with a conditional `UPDATE ... WHERE status = 'queued'`, so a duplicate delivery is harmless.
- Dispatch policy per job type: `async_only`, `async_preferred` (sync fallback allowed) or `sync_only`.
- The sync fallback is bounded by a semaphore (`AI_SYNC_MAX_CONCURRENCY`) and a deadline
  (`AI_SYNC_TIMEOUT_MS`). When both paths are unavailable, the API returns 503 with `Retry-After` and
  the job stays persisted as `deferred`.
- A Rust reconciler requeues `queued` and `deferred` jobs older than N seconds and times out jobs stuck in `running`.
- Retries use exponential backoff with jitter and a per-type attempt limit, then move to `dead`
  (visible to admins).

## Alternatives considered
- **Celery or RQ**: Python-centric, makes Redis or RabbitMQ mandatory, and hides job state from Rust.
- **PostgreSQL-only queue (`SKIP LOCKED`)**: viable and simpler. Kept as the fallback consumer design if
  Redis turns out to add no value in practice.

## Consequences
- Integration tests cover both `REDIS_MODE=disabled` and `REDIS_MODE=optional`.
