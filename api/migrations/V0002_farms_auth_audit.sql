-- P3 (#37): farm-scoped authorization, token revocation and audit log (ADR-0002).
-- Expand-only: legacy columns stay, so the Next.js handlers keep working during migration.

-- Bumped on logout / password change; tokens carrying an older version are rejected.
ALTER TABLE "user" ADD COLUMN IF NOT EXISTS "token_version" integer NOT NULL DEFAULT 0;

CREATE TABLE IF NOT EXISTS farms (
    id integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    name text NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 120),
    location text,
    area_hectares double precision CHECK (area_hectares IS NULL OR area_hectares > 0),
    owner_user_id integer NOT NULL REFERENCES "user"(id),
    status integer NOT NULL DEFAULT 1,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS farms_owner_user_id_idx ON farms (owner_user_id);

CREATE TABLE IF NOT EXISTS farm_memberships (
    farm_id integer NOT NULL REFERENCES farms(id) ON DELETE CASCADE,
    user_id integer NOT NULL REFERENCES "user"(id) ON DELETE CASCADE,
    role text NOT NULL CHECK (role IN ('farm_owner', 'farm_manager', 'field_worker', 'agronomist')),
    status integer NOT NULL DEFAULT 1,
    created_by integer REFERENCES "user"(id),
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (farm_id, user_id)
);
CREATE INDEX IF NOT EXISTS farm_memberships_user_id_idx ON farm_memberships (user_id);

-- Farm scope on legacy domain tables (nullable until every writer sets it).
ALTER TABLE stock ADD COLUMN IF NOT EXISTS farm_id integer REFERENCES farms(id);
ALTER TABLE soil_data ADD COLUMN IF NOT EXISTS farm_id integer REFERENCES farms(id);
ALTER TABLE crop_prediction ADD COLUMN IF NOT EXISTS farm_id integer REFERENCES farms(id);
ALTER TABLE worker ADD COLUMN IF NOT EXISTS farm_id integer REFERENCES farms(id);
CREATE INDEX IF NOT EXISTS stock_farm_id_idx ON stock (farm_id);
CREATE INDEX IF NOT EXISTS soil_data_farm_id_idx ON soil_data (farm_id);
CREATE INDEX IF NOT EXISTS crop_prediction_farm_id_idx ON crop_prediction (farm_id);
CREATE INDEX IF NOT EXISTS worker_farm_id_idx ON worker (farm_id);

-- Backfill: one default farm for every user who is a FARMER or already owns farm data.
INSERT INTO farms (name, owner_user_id)
SELECT left(u.name || '''s farm', 120), u.id
FROM "user" u
WHERE NOT EXISTS (SELECT 1 FROM farms f WHERE f.owner_user_id = u.id)
  AND (
        EXISTS (SELECT 1 FROM user_role ur JOIN role r ON r.id = ur.role_id
                WHERE ur.user_id = u.id AND r.name = 'FARMER')
     OR EXISTS (SELECT 1 FROM stock s WHERE s.user_id = u.id)
     OR EXISTS (SELECT 1 FROM soil_data sd WHERE sd.user_id = u.id)
     OR EXISTS (SELECT 1 FROM crop_prediction cp WHERE cp.user_id = u.id)
  );

INSERT INTO farm_memberships (farm_id, user_id, role)
SELECT f.id, f.owner_user_id, 'farm_owner' FROM farms f
ON CONFLICT DO NOTHING;

WITH first_farm AS (SELECT owner_user_id, min(id) AS farm_id FROM farms GROUP BY owner_user_id)
UPDATE stock t SET farm_id = ff.farm_id FROM first_farm ff
WHERE t.farm_id IS NULL AND ff.owner_user_id = t.user_id;

WITH first_farm AS (SELECT owner_user_id, min(id) AS farm_id FROM farms GROUP BY owner_user_id)
UPDATE soil_data t SET farm_id = ff.farm_id FROM first_farm ff
WHERE t.farm_id IS NULL AND ff.owner_user_id = t.user_id;

WITH first_farm AS (SELECT owner_user_id, min(id) AS farm_id FROM farms GROUP BY owner_user_id)
UPDATE crop_prediction t SET farm_id = ff.farm_id FROM first_farm ff
WHERE t.farm_id IS NULL AND ff.owner_user_id = t.user_id;

-- Legacy workers belong to whoever recruited them (worker.created_by, else user.parent_user_id).
WITH first_farm AS (SELECT owner_user_id, min(id) AS farm_id FROM farms GROUP BY owner_user_id)
UPDATE worker w SET farm_id = ff.farm_id
FROM "user" u, first_farm ff
WHERE w.farm_id IS NULL AND u.id = w.user_id
  AND ff.owner_user_id = coalesce(w.created_by, u.parent_user_id);

INSERT INTO farm_memberships (farm_id, user_id, role, created_by)
SELECT w.farm_id, w.user_id, 'field_worker', w.created_by FROM worker w
WHERE w.farm_id IS NOT NULL AND w.status = 1
ON CONFLICT DO NOTHING;

CREATE TABLE IF NOT EXISTS audit_logs (
    id bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    actor_user_id integer REFERENCES "user"(id),
    action text NOT NULL,
    entity_type text NOT NULL,
    entity_id text,
    farm_id integer REFERENCES farms(id) ON DELETE SET NULL,
    detail jsonb NOT NULL DEFAULT '{}'::jsonb,
    request_id text,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS audit_logs_farm_id_created_at_idx ON audit_logs (farm_id, created_at DESC);
CREATE INDEX IF NOT EXISTS audit_logs_actor_created_at_idx ON audit_logs (actor_user_id, created_at DESC);
