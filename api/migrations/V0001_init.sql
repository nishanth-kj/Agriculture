-- Initial schema. Primary keys are named <table>_id.
-- Global roles are GlobalRole codes in user_role.role_id: 1 = ADMIN, 2 = FARMER, 3 = WORKER.

-- ---------------------------------------------------------------------------
-- 1. Users and global roles
-- ---------------------------------------------------------------------------
CREATE TABLE "user" (
    "user_id" integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    "username" text NOT NULL,
    "email" text,
    "name" text NOT NULL,
    "password" text NOT NULL,
    "phone" text,
    "avatar" bytea,
    "parent_user_id" integer,
    "status" integer DEFAULT 1 NOT NULL,
    "created_by" integer,
    "created_at" bigint DEFAULT extract(epoch from now())::bigint NOT NULL,
    "updated_by" integer,
    "updated_at" bigint DEFAULT extract(epoch from now())::bigint NOT NULL,
    -- Bumped on logout / password change; tokens carrying an older version are rejected.
    "token_version" integer DEFAULT 0 NOT NULL,
    CONSTRAINT "user_username_unique" UNIQUE ("username"),
    CONSTRAINT "user_email_unique" UNIQUE ("email"),
    CONSTRAINT "user_parent_user_id_user_id_fk" FOREIGN KEY ("parent_user_id") REFERENCES "user"("user_id"),
    CONSTRAINT "user_created_by_user_id_fk" FOREIGN KEY ("created_by") REFERENCES "user"("user_id"),
    CONSTRAINT "user_updated_by_user_id_fk" FOREIGN KEY ("updated_by") REFERENCES "user"("user_id")
);
CREATE INDEX "parent_user_id_idx" ON "user" ("parent_user_id");
CREATE INDEX "user_status_idx" ON "user" ("status");

-- role_id is a GlobalRole code (1 = ADMIN, 2 = FARMER, 3 = WORKER).
CREATE TABLE "user_role" (
    "user_id" integer NOT NULL,
    "role_id" integer NOT NULL,
    "status" integer DEFAULT 1 NOT NULL,
    "created_by" integer,
    "created_at" bigint DEFAULT extract(epoch from now())::bigint NOT NULL,
    "updated_by" integer,
    "updated_at" bigint DEFAULT extract(epoch from now())::bigint NOT NULL,
    CONSTRAINT "user_role_user_id_role_id_pk" PRIMARY KEY ("user_id", "role_id"),
    CONSTRAINT "user_role_user_id_user_id_fk" FOREIGN KEY ("user_id") REFERENCES "user"("user_id") ON DELETE CASCADE,
    CONSTRAINT "user_role_created_by_user_id_fk" FOREIGN KEY ("created_by") REFERENCES "user"("user_id"),
    CONSTRAINT "user_role_updated_by_user_id_fk" FOREIGN KEY ("updated_by") REFERENCES "user"("user_id")
);
CREATE INDEX "user_role_role_id_idx" ON "user_role" ("role_id");
CREATE INDEX "user_role_status_idx" ON "user_role" ("status");

-- ---------------------------------------------------------------------------
-- 2. Farms and memberships (ADR-0002)
-- ---------------------------------------------------------------------------
CREATE TABLE farms (
    farms_id integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    name text NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 120),
    location text,
    area_hectares double precision CHECK (area_hectares IS NULL OR area_hectares > 0),
    owner_user_id integer NOT NULL REFERENCES "user"(user_id),
    status integer NOT NULL DEFAULT 1,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX farms_owner_user_id_idx ON farms (owner_user_id);

CREATE TABLE farm_memberships (
    farm_id integer NOT NULL REFERENCES farms(farms_id) ON DELETE CASCADE,
    user_id integer NOT NULL REFERENCES "user"(user_id) ON DELETE CASCADE,
    role text NOT NULL CHECK (role IN ('farm_owner', 'farm_manager', 'field_worker', 'agronomist')),
    status integer NOT NULL DEFAULT 1,
    created_by integer REFERENCES "user"(user_id),
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (farm_id, user_id)
);
CREATE INDEX farm_memberships_user_id_idx ON farm_memberships (user_id);

-- ---------------------------------------------------------------------------
-- 3. Farm data
-- ---------------------------------------------------------------------------
CREATE TABLE "stock" (
    "stock_id" integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    "name" text NOT NULL,
    "quantity" integer NOT NULL,
    "location" text NOT NULL,
    "cost" numeric(12, 2) NOT NULL,
    "selling_price" numeric(12, 2) NOT NULL,
    "user_id" integer NOT NULL,
    "status" integer DEFAULT 1 NOT NULL,
    "created_by" integer,
    "created_at" bigint DEFAULT extract(epoch from now())::bigint NOT NULL,
    "updated_by" integer,
    "updated_at" bigint DEFAULT extract(epoch from now())::bigint NOT NULL,
    "farm_id" integer REFERENCES farms(farms_id),
    CONSTRAINT "stock_user_id_user_id_fk" FOREIGN KEY ("user_id") REFERENCES "user"("user_id"),
    CONSTRAINT "stock_created_by_user_id_fk" FOREIGN KEY ("created_by") REFERENCES "user"("user_id"),
    CONSTRAINT "stock_updated_by_user_id_fk" FOREIGN KEY ("updated_by") REFERENCES "user"("user_id")
);

CREATE TABLE "soil_data" (
    "soil_data_id" integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    "user_id" integer NOT NULL,
    "b" double precision NOT NULL,
    "cu" double precision NOT NULL,
    "ec" double precision NOT NULL,
    "fe" double precision NOT NULL,
    "k" double precision NOT NULL,
    "mn" double precision NOT NULL,
    "n" double precision NOT NULL,
    "oc" double precision NOT NULL,
    "p" double precision NOT NULL,
    "s" double precision NOT NULL,
    "zn" double precision NOT NULL,
    "confidence" double precision NOT NULL,
    "fertility_class" text NOT NULL,
    "ph" double precision NOT NULL,
    "status" integer DEFAULT 1 NOT NULL,
    "created_by" integer,
    "created_at" bigint DEFAULT extract(epoch from now())::bigint NOT NULL,
    "updated_by" integer,
    "updated_at" bigint DEFAULT extract(epoch from now())::bigint NOT NULL,
    "farm_id" integer REFERENCES farms(farms_id),
    CONSTRAINT "soil_data_user_id_user_id_fk" FOREIGN KEY ("user_id") REFERENCES "user"("user_id"),
    CONSTRAINT "soil_data_created_by_user_id_fk" FOREIGN KEY ("created_by") REFERENCES "user"("user_id"),
    CONSTRAINT "soil_data_updated_by_user_id_fk" FOREIGN KEY ("updated_by") REFERENCES "user"("user_id")
);

CREATE TABLE "worker" (
    "worker_id" integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    "user_id" integer NOT NULL,
    "farm" text,
    "role" text,
    "status" integer DEFAULT 1 NOT NULL,
    "created_by" integer,
    "created_at" bigint DEFAULT extract(epoch from now())::bigint NOT NULL,
    "updated_by" integer,
    "updated_at" bigint DEFAULT extract(epoch from now())::bigint NOT NULL,
    "farm_id" integer REFERENCES farms(farms_id),
    CONSTRAINT "worker_user_id_unique" UNIQUE ("user_id"),
    CONSTRAINT "worker_user_id_user_id_fk" FOREIGN KEY ("user_id") REFERENCES "user"("user_id"),
    CONSTRAINT "worker_created_by_user_id_fk" FOREIGN KEY ("created_by") REFERENCES "user"("user_id"),
    CONSTRAINT "worker_updated_by_user_id_fk" FOREIGN KEY ("updated_by") REFERENCES "user"("user_id")
);

CREATE TABLE "crop_prediction" (
    "crop_prediction_id" integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    "user_id" integer NOT NULL,
    "soil_data_id" integer,
    "crop" text NOT NULL,
    "state" text NOT NULL,
    "season" text NOT NULL,
    "area_hectares" double precision NOT NULL,
    "custom_question" text,
    "prediction" text,
    "yield_per_hectare" text,
    "total_yield" text,
    "profitability" text,
    "techniques" text,
    "raw_ai_response" text,
    "created_at" bigint DEFAULT extract(epoch from now())::bigint NOT NULL,
    "farm_id" integer REFERENCES farms(farms_id),
    CONSTRAINT "crop_prediction_user_id_user_id_fk" FOREIGN KEY ("user_id") REFERENCES "user"("user_id"),
    CONSTRAINT "crop_prediction_soil_data_id_soil_data_id_fk" FOREIGN KEY ("soil_data_id") REFERENCES "soil_data"("soil_data_id")
);

CREATE INDEX "stock_user_id_idx" ON "stock" ("user_id");
CREATE INDEX "stock_status_idx" ON "stock" ("status");
CREATE INDEX "stock_created_at_idx" ON "stock" ("created_at");
CREATE INDEX stock_farm_id_idx ON stock (farm_id);
CREATE INDEX "soil_data_user_id_idx" ON "soil_data" ("user_id");
CREATE INDEX "soil_data_status_idx" ON "soil_data" ("status");
CREATE INDEX "soil_data_created_at_idx" ON "soil_data" ("created_at");
CREATE INDEX soil_data_farm_id_idx ON soil_data (farm_id);
CREATE INDEX "worker_user_id_idx" ON "worker" ("user_id");
CREATE INDEX "worker_status_idx" ON "worker" ("status");
CREATE INDEX worker_farm_id_idx ON worker (farm_id);
CREATE INDEX "crop_prediction_user_id_idx" ON "crop_prediction" ("user_id");
CREATE INDEX "crop_prediction_created_at_idx" ON "crop_prediction" ("created_at");
CREATE INDEX crop_prediction_farm_id_idx ON crop_prediction (farm_id);

-- ---------------------------------------------------------------------------
-- 4. Audit log
-- ---------------------------------------------------------------------------
CREATE TABLE audit_logs (
    audit_logs_id bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    actor_user_id integer REFERENCES "user"(user_id),
    action text NOT NULL,
    entity_type text NOT NULL,
    entity_id text,
    farm_id integer REFERENCES farms(farms_id) ON DELETE SET NULL,
    detail jsonb NOT NULL DEFAULT '{}'::jsonb,
    request_id text,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX audit_logs_farm_id_created_at_idx ON audit_logs (farm_id, created_at DESC);
CREATE INDEX audit_logs_actor_created_at_idx ON audit_logs (actor_user_id, created_at DESC);

-- ---------------------------------------------------------------------------
-- 5. Job queue (ADR-0005): workers claim with FOR UPDATE SKIP LOCKED and hold a lease
--    that a heartbeat extends; expired leases are swept back to PENDING (or DEAD).
-- ---------------------------------------------------------------------------
CREATE TABLE jobs (
    jobs_id uuid PRIMARY KEY,
    job_type text NOT NULL,
    status text NOT NULL DEFAULT 'PENDING'
        CHECK (status IN ('PENDING', 'RUNNING', 'COMPLETED', 'FAILED', 'DEAD', 'CANCELLED')),
    farm_id integer REFERENCES farms(farms_id) ON DELETE SET NULL,
    created_by integer REFERENCES "user"(user_id),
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
CREATE INDEX jobs_claim_idx ON jobs (priority DESC, run_at, created_at) WHERE status = 'PENDING';
-- Sweeper path.
CREATE INDEX jobs_lease_idx ON jobs (lease_expires_at) WHERE status = 'RUNNING';
CREATE INDEX jobs_farm_created_idx ON jobs (farm_id, created_at DESC);
CREATE INDEX jobs_created_by_created_idx ON jobs (created_by, created_at DESC);
-- Idempotency: one job per (caller, key). Scheduler keys use created_by of the schedule.
CREATE UNIQUE INDEX jobs_idempotency_idx ON jobs (coalesce(created_by, 0), idempotency_key)
    WHERE idempotency_key IS NOT NULL;

-- ---------------------------------------------------------------------------
-- 6. Scheduler (ADR-0006): a schedule fires by inserting a schedule_runs row; the primary
--    key (schedule_id, fire_time) makes a double fire impossible across worker replicas.
-- ---------------------------------------------------------------------------
CREATE TABLE schedules (
    schedules_id uuid PRIMARY KEY,
    name text NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 120),
    farm_id integer REFERENCES farms(farms_id) ON DELETE CASCADE,
    job_type text NOT NULL,
    input jsonb NOT NULL DEFAULT '{}'::jsonb,
    cron_expression text NOT NULL,
    timezone text NOT NULL DEFAULT 'UTC',
    enabled boolean NOT NULL DEFAULT true,
    next_run_at timestamptz NOT NULL,
    last_run_at timestamptz,
    created_by integer REFERENCES "user"(user_id),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX schedules_due_idx ON schedules (next_run_at) WHERE enabled;
CREATE INDEX schedules_farm_idx ON schedules (farm_id);

CREATE TABLE schedule_runs (
    schedule_id uuid NOT NULL REFERENCES schedules(schedules_id) ON DELETE CASCADE,
    fire_time timestamptz NOT NULL,
    job_id uuid REFERENCES jobs(jobs_id) ON DELETE SET NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (schedule_id, fire_time)
);

-- ---------------------------------------------------------------------------
-- 7. Notifications
-- ---------------------------------------------------------------------------
CREATE TABLE notifications (
    notifications_id bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    user_id integer NOT NULL REFERENCES "user"(user_id) ON DELETE CASCADE,
    farm_id integer REFERENCES farms(farms_id) ON DELETE CASCADE,
    title text NOT NULL,
    body text NOT NULL DEFAULT '',
    job_id uuid REFERENCES jobs(jobs_id) ON DELETE SET NULL,
    read_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX notifications_user_created_idx ON notifications (user_id, created_at DESC);


-- Demo users/passwords are not created; use `agriculture-api create-admin`.
