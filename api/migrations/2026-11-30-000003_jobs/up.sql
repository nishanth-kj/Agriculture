-- P6 (#40): durable job queue on PostgreSQL (ADR-0005). Workers claim with
-- FOR UPDATE SKIP LOCKED and hold a lease that a heartbeat extends; expired leases are
-- swept back to PENDING (or DEAD once attempts are exhausted).

CREATE TABLE IF NOT EXISTS jobs (
    id uuid PRIMARY KEY,
    job_type text NOT NULL,
    status text NOT NULL DEFAULT 'PENDING'
        CHECK (status IN ('PENDING', 'RUNNING', 'COMPLETED', 'FAILED', 'DEAD', 'CANCELLED')),
    farm_id integer REFERENCES farms(id) ON DELETE SET NULL,
    created_by integer REFERENCES "user"(id),
    input jsonb NOT NULL DEFAULT '{}'::jsonb,
    result jsonb,
    error text,
    attempts integer NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    max_attempts integer NOT NULL DEFAULT 5 CHECK (max_attempts >= 1),
    priority integer NOT NULL DEFAULT 0,
    run_at timestamptz NOT NULL DEFAULT now(),
    locked_by text,
    lease_expires_at timestamptz,
    idempotency_key text,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    started_at timestamptz,
    finished_at timestamptz
);

-- Claim path: only PENDING rows, ordered as the claim query orders them.
CREATE INDEX IF NOT EXISTS jobs_claim_idx ON jobs (priority DESC, run_at, created_at) WHERE status = 'PENDING';
-- Sweeper path.
CREATE INDEX IF NOT EXISTS jobs_lease_idx ON jobs (lease_expires_at) WHERE status = 'RUNNING';
CREATE INDEX IF NOT EXISTS jobs_farm_created_idx ON jobs (farm_id, created_at DESC);
CREATE INDEX IF NOT EXISTS jobs_created_by_created_idx ON jobs (created_by, created_at DESC);
-- Idempotency: one job per (caller, key). Scheduler keys use created_by of the schedule.
CREATE UNIQUE INDEX IF NOT EXISTS jobs_idempotency_idx ON jobs (coalesce(created_by, 0), idempotency_key)
    WHERE idempotency_key IS NOT NULL;
