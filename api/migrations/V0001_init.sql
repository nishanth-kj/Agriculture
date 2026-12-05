-- V0001: initial schema.
--
-- Conventions
--   * Primary keys are named <table>_id.
--   * "user" is quoted because USER is a reserved word; nothing else needs quotes.
--   * status: 1 = active, 0 = inactive (soft delete).
--   * Legacy farm-data tables keep epoch-second bigint timestamps and created_by/updated_by;
--     newer tables use timestamptz.
--
-- Demo users are not created; use `agriculture-api create-admin`.

-- ===========================================================================
-- 1. Users and global roles
-- ===========================================================================

CREATE TABLE "user" (
    user_id        integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    username       text    NOT NULL CONSTRAINT user_username_unique UNIQUE,
    email          text             CONSTRAINT user_email_unique UNIQUE,
    name           text    NOT NULL,
    password       text    NOT NULL,
    phone          text,
    avatar         bytea,
    parent_user_id integer REFERENCES "user" (user_id),
    -- Bumped on logout or password change; tokens with an older version are rejected.
    token_version  integer NOT NULL DEFAULT 0,
    status         integer NOT NULL DEFAULT 1,
    created_by     integer REFERENCES "user" (user_id),
    created_at     bigint  NOT NULL DEFAULT extract(epoch FROM now())::bigint,
    updated_by     integer REFERENCES "user" (user_id),
    updated_at     bigint  NOT NULL DEFAULT extract(epoch FROM now())::bigint
);
CREATE INDEX parent_user_id_idx ON "user" (parent_user_id);
CREATE INDEX user_status_idx    ON "user" (status);

-- role_id is a GlobalRole code: 1 = ADMIN, 2 = FARMER, 3 = WORKER.
CREATE TABLE user_role (
    user_id    integer NOT NULL REFERENCES "user" (user_id) ON DELETE CASCADE,
    role_id    integer NOT NULL,
    status     integer NOT NULL DEFAULT 1,
    created_by integer REFERENCES "user" (user_id),
    created_at bigint  NOT NULL DEFAULT extract(epoch FROM now())::bigint,
    updated_by integer REFERENCES "user" (user_id),
    updated_at bigint  NOT NULL DEFAULT extract(epoch FROM now())::bigint,
    CONSTRAINT user_role_user_id_role_id_pk PRIMARY KEY (user_id, role_id)
);
CREATE INDEX user_role_role_id_idx ON user_role (role_id);
CREATE INDEX user_role_status_idx  ON user_role (status);

-- ===========================================================================
-- 2. Farms and memberships (ADR-0002)
-- ===========================================================================

CREATE TABLE farms (
    farms_id      integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    name          text    NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 120),
    location      text,
    area_hectares double precision CHECK (area_hectares IS NULL OR area_hectares > 0),
    owner_user_id integer NOT NULL REFERENCES "user" (user_id),
    status        integer NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX farms_owner_user_id_idx ON farms (owner_user_id);

CREATE TABLE farm_memberships (
    farm_id    integer NOT NULL REFERENCES farms (farms_id) ON DELETE CASCADE,
    user_id    integer NOT NULL REFERENCES "user" (user_id) ON DELETE CASCADE,
    role       text    NOT NULL
               CHECK (role IN ('farm_owner', 'farm_manager', 'field_worker', 'agronomist')),
    status     integer NOT NULL DEFAULT 1,
    created_by integer REFERENCES "user" (user_id),
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (farm_id, user_id)
);
CREATE INDEX farm_memberships_user_id_idx ON farm_memberships (user_id);

-- ===========================================================================
-- 3. Farm data
-- ===========================================================================

-- Inventory items.
CREATE TABLE stock (
    stock_id      integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    farm_id       integer REFERENCES farms (farms_id),
    user_id       integer NOT NULL REFERENCES "user" (user_id),
    name          text    NOT NULL,
    quantity      integer NOT NULL,
    location      text    NOT NULL,
    cost          numeric(12, 2) NOT NULL,
    selling_price numeric(12, 2) NOT NULL,
    status        integer NOT NULL DEFAULT 1,
    created_by    integer REFERENCES "user" (user_id),
    created_at    bigint  NOT NULL DEFAULT extract(epoch FROM now())::bigint,
    updated_by    integer REFERENCES "user" (user_id),
    updated_at    bigint  NOT NULL DEFAULT extract(epoch FROM now())::bigint
);
CREATE INDEX stock_farm_id_idx    ON stock (farm_id);
CREATE INDEX stock_user_id_idx    ON stock (user_id);
CREATE INDEX stock_status_idx     ON stock (status);
CREATE INDEX stock_created_at_idx ON stock (created_at);

-- Soil tests: the 12 measured parameters plus the model's fertility result.
CREATE TABLE soil_data (
    soil_data_id    integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    farm_id         integer REFERENCES farms (farms_id),
    user_id         integer NOT NULL REFERENCES "user" (user_id),
    n               double precision NOT NULL,
    p               double precision NOT NULL,
    k               double precision NOT NULL,
    ph              double precision NOT NULL,
    ec              double precision NOT NULL,
    oc              double precision NOT NULL,
    s               double precision NOT NULL,
    zn              double precision NOT NULL,
    fe              double precision NOT NULL,
    cu              double precision NOT NULL,
    mn              double precision NOT NULL,
    b               double precision NOT NULL,
    fertility_class text    NOT NULL,
    confidence      double precision NOT NULL,
    status          integer NOT NULL DEFAULT 1,
    created_by      integer REFERENCES "user" (user_id),
    created_at      bigint  NOT NULL DEFAULT extract(epoch FROM now())::bigint,
    updated_by      integer REFERENCES "user" (user_id),
    updated_at      bigint  NOT NULL DEFAULT extract(epoch FROM now())::bigint
);
CREATE INDEX soil_data_farm_id_idx    ON soil_data (farm_id);
CREATE INDEX soil_data_user_id_idx    ON soil_data (user_id);
CREATE INDEX soil_data_status_idx     ON soil_data (status);
CREATE INDEX soil_data_created_at_idx ON soil_data (created_at);

-- Workers created by an admin; farm and role are free-text labels.
CREATE TABLE worker (
    worker_id  integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    farm_id    integer REFERENCES farms (farms_id),
    user_id    integer NOT NULL REFERENCES "user" (user_id)
               CONSTRAINT worker_user_id_unique UNIQUE,
    farm       text,
    role       text,
    status     integer NOT NULL DEFAULT 1,
    created_by integer REFERENCES "user" (user_id),
    created_at bigint  NOT NULL DEFAULT extract(epoch FROM now())::bigint,
    updated_by integer REFERENCES "user" (user_id),
    updated_at bigint  NOT NULL DEFAULT extract(epoch FROM now())::bigint
);
CREATE INDEX worker_farm_id_idx ON worker (farm_id);
CREATE INDEX worker_user_id_idx ON worker (user_id);
CREATE INDEX worker_status_idx  ON worker (status);

-- Crop-yield predictions: the request, the AI's text answer and the fields parsed from it.
CREATE TABLE crop_prediction (
    crop_prediction_id integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    farm_id            integer REFERENCES farms (farms_id),
    user_id            integer NOT NULL REFERENCES "user" (user_id),
    soil_data_id       integer REFERENCES soil_data (soil_data_id),
    crop               text    NOT NULL,
    state              text    NOT NULL,
    season             text    NOT NULL,
    area_hectares      double precision NOT NULL,
    custom_question    text,
    prediction         text,
    yield_per_hectare  text,
    total_yield        text,
    profitability      text,
    techniques         text,
    raw_ai_response    text,
    created_at         bigint  NOT NULL DEFAULT extract(epoch FROM now())::bigint
);
CREATE INDEX crop_prediction_farm_id_idx    ON crop_prediction (farm_id);
CREATE INDEX crop_prediction_user_id_idx    ON crop_prediction (user_id);
CREATE INDEX crop_prediction_created_at_idx ON crop_prediction (created_at);

-- ===========================================================================
-- 4. Audit log
-- ===========================================================================

CREATE TABLE audit_logs (
    audit_logs_id bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    actor_user_id integer REFERENCES "user" (user_id),
    farm_id       integer REFERENCES farms (farms_id) ON DELETE SET NULL,
    action        text    NOT NULL,
    entity_type   text    NOT NULL,
    entity_id     text,
    detail        jsonb   NOT NULL DEFAULT '{}'::jsonb,
    request_id    text,
    created_at    timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX audit_logs_farm_id_created_at_idx ON audit_logs (farm_id, created_at DESC);
CREATE INDEX audit_logs_actor_created_at_idx   ON audit_logs (actor_user_id, created_at DESC);

-- ===========================================================================
-- 5. Job queue (ADR-0005)
--    Workers claim PENDING rows with FOR UPDATE SKIP LOCKED and hold a lease that a
--    heartbeat extends; expired leases are swept back to PENDING (or DEAD).
-- ===========================================================================

CREATE TABLE jobs (
    jobs_id          uuid    PRIMARY KEY,
    job_type         text    NOT NULL,
    status           text    NOT NULL DEFAULT 'PENDING'
                     CHECK (status IN ('PENDING', 'RUNNING', 'COMPLETED', 'FAILED', 'DEAD', 'CANCELLED')),
    farm_id          integer REFERENCES farms (farms_id) ON DELETE SET NULL,
    created_by       integer REFERENCES "user" (user_id),
    input            jsonb   NOT NULL DEFAULT '{}'::jsonb,
    result           jsonb,
    error            text,
    attempts         integer NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    max_attempts     integer NOT NULL DEFAULT 5 CHECK (max_attempts >= 1),
    priority         integer NOT NULL DEFAULT 0,
    run_at           timestamptz NOT NULL DEFAULT now(),
    locked_by        text,
    lease_expires_at timestamptz,
    idempotency_key  text,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    started_at       timestamptz,
    finished_at      timestamptz
);
-- Claim: PENDING rows in claim order.
CREATE INDEX jobs_claim_idx ON jobs (priority DESC, run_at, created_at) WHERE status = 'PENDING';
-- Sweeper: running jobs by lease expiry.
CREATE INDEX jobs_lease_idx ON jobs (lease_expires_at) WHERE status = 'RUNNING';
CREATE INDEX jobs_farm_created_idx       ON jobs (farm_id, created_at DESC);
CREATE INDEX jobs_created_by_created_idx ON jobs (created_by, created_at DESC);
-- Idempotency: one job per (caller, key); scheduled jobs use the schedule's created_by.
CREATE UNIQUE INDEX jobs_idempotency_idx ON jobs (coalesce(created_by, 0), idempotency_key)
    WHERE idempotency_key IS NOT NULL;

-- ===========================================================================
-- 6. Scheduler (ADR-0006)
--    A schedule fires by inserting a schedule_runs row; the primary key
--    (schedule_id, fire_time) makes a double fire impossible across replicas.
-- ===========================================================================

CREATE TABLE schedules (
    schedules_id    uuid    PRIMARY KEY,
    farm_id         integer REFERENCES farms (farms_id) ON DELETE CASCADE,
    name            text    NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 120),
    job_type        text    NOT NULL,
    input           jsonb   NOT NULL DEFAULT '{}'::jsonb,
    cron_expression text    NOT NULL,
    timezone        text    NOT NULL DEFAULT 'UTC',
    enabled         boolean NOT NULL DEFAULT true,
    next_run_at     timestamptz NOT NULL,
    last_run_at     timestamptz,
    created_by      integer REFERENCES "user" (user_id),
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX schedules_due_idx  ON schedules (next_run_at) WHERE enabled;
CREATE INDEX schedules_farm_idx ON schedules (farm_id);

CREATE TABLE schedule_runs (
    schedule_id uuid        NOT NULL REFERENCES schedules (schedules_id) ON DELETE CASCADE,
    fire_time   timestamptz NOT NULL,
    job_id      uuid        REFERENCES jobs (jobs_id) ON DELETE SET NULL,
    created_at  timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (schedule_id, fire_time)
);

-- ===========================================================================
-- 7. Notifications
-- ===========================================================================

CREATE TABLE notifications (
    notifications_id bigint  PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    user_id          integer NOT NULL REFERENCES "user" (user_id) ON DELETE CASCADE,
    farm_id          integer REFERENCES farms (farms_id) ON DELETE CASCADE,
    job_id           uuid    REFERENCES jobs (jobs_id) ON DELETE SET NULL,
    title            text    NOT NULL,
    body             text    NOT NULL DEFAULT '',
    read_at          timestamptz,
    created_at       timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX notifications_user_created_idx ON notifications (user_id, created_at DESC);
