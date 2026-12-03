-- P7 (#42): durable scheduler (ADR-0006). A schedule fires by inserting a schedule_runs row;
-- the primary key (schedule_id, fire_time) makes a double fire impossible even if two
-- agriculture-api worker replicas tick at the same moment.

CREATE TABLE IF NOT EXISTS schedules (
    id uuid PRIMARY KEY,
    name text NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 120),
    farm_id integer REFERENCES farms(id) ON DELETE CASCADE,
    job_type text NOT NULL,
    input jsonb NOT NULL DEFAULT '{}'::jsonb,
    cron_expression text NOT NULL,
    timezone text NOT NULL DEFAULT 'UTC',
    enabled boolean NOT NULL DEFAULT true,
    next_run_at timestamptz NOT NULL,
    last_run_at timestamptz,
    created_by integer REFERENCES "user"(id),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS schedules_due_idx ON schedules (next_run_at) WHERE enabled;
CREATE INDEX IF NOT EXISTS schedules_farm_idx ON schedules (farm_id);

CREATE TABLE IF NOT EXISTS schedule_runs (
    schedule_id uuid NOT NULL REFERENCES schedules(id) ON DELETE CASCADE,
    fire_time timestamptz NOT NULL,
    job_id uuid REFERENCES jobs(id) ON DELETE SET NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (schedule_id, fire_time)
);

CREATE TABLE IF NOT EXISTS notifications (
    id bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    user_id integer NOT NULL REFERENCES "user"(id) ON DELETE CASCADE,
    farm_id integer REFERENCES farms(id) ON DELETE CASCADE,
    title text NOT NULL,
    body text NOT NULL DEFAULT '',
    job_id uuid REFERENCES jobs(id) ON DELETE SET NULL,
    read_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS notifications_user_created_idx ON notifications (user_id, created_at DESC);
