# Runbook: Incidents

Start every investigation from the `x-request-id` (API responses) or
`job_id` (job logs). Both appear in the JSON logs.

## API down

1. `curl -fsS $API/health/live`. If it fails, the process is down; check container
   restarts and the last log lines (startup errors such as a configuration error or
   failed migrations are logged as `level=ERROR`).
2. If `/health/live` passes but `/health/ready` returns 503, PostgreSQL is unreachable:
   check the database, the credentials and the pool size (`DB_POOL_SIZE`).

## Elevated 5xx

1. Filter logs for `"http.status_code":5` and group by `http.route`.
2. 500 responses log the internal detail as `"message":"internal error"` with `detail`,
   but the client sees only a generic message.
3. A recent deploy is the likeliest cause; roll back ([deploy.md](deploy.md#rollback)).

## Credential stuffing

`agri_login_rate_limited_total` is climbing.

1. Check audit logs: `GET /api/v1/admin/audit-logs` with action `auth.login_failed`.
2. Block abusive IPs at the load balancer.
3. Consider lowering `LOGIN_RATE_PER_MINUTE`.

## Job backlog

`agri_jobs_oldest_pending_seconds` is high.

1. Are workers running? Look for `job workers started` and `job started` log lines.
2. Is the AI service failing? `agri_jobs{status="PENDING"}` growing alongside repeated
   `job attempt failed` logs points at the AI service. Check `/internal/v1/health/` and
   its logs; 503s mean the model or Gemini is unavailable.
3. To scale, add `worker` replicas. Claims use `SKIP LOCKED`, so more workers never
   duplicate work.

Inspect the queue:

```sql
SELECT job_type, status, count(*), min(run_at) FROM jobs GROUP BY 1, 2 ORDER BY 1, 2;
```

## Dead jobs

A job becomes `DEAD` after it exhausts its retries. Its `error` column holds the last
failure.

```sql
SELECT id, job_type, attempts, error, updated_at FROM jobs WHERE status = 'DEAD' ORDER BY updated_at DESC LIMIT 20;
```

After fixing the cause, re-queue selected jobs:

```sql
UPDATE jobs SET status = 'PENDING', attempts = 0, run_at = now(), error = NULL, finished_at = NULL
WHERE id = '<uuid>' AND status = 'DEAD';
```

## Stuck RUNNING jobs

Jobs whose worker died stay `RUNNING` until their lease expires. The sweeper returns them
to `PENDING` within `LEASE_DURATION_SECONDS` plus 30 s; this needs no manual action.

## AI service slow

`?wait=true` keeps falling back to 202, measured by `agri_sync_fallbacks_total`. Clients
still get results through polling.

- If the AI service is saturated, scale `ai`.
- Raising `AI_SYNC_TIMEOUT_MS` trades API latency for fewer fallbacks.
- Lowering `AI_SYNC_MAX_CONCURRENCY` protects the API.

## Data restore

Restore the latest `pg_dump` into a new database with `pg_restore --no-owner`, check
`schema_migrations` and row counts, then point `DATABASE_URL` at it.
