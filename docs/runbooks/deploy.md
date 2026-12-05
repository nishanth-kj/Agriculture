# Runbook: Deploy and configure

## Services

| Service | Image / command | Scale | Needs |
| --- | --- | --- | --- |
| api | `ghcr.io/<owner>/agriculture-api` → `/app/agriculture-api` | ≥ 2 replicas behind a load balancer | PostgreSQL, ai |
| worker | same image → `/app/agriculture-api worker` | 1+ (each runs workers, sweeper and scheduler; scheduler is safe with many) | PostgreSQL, ai |
| ai | `ghcr.io/<owner>/agriculture-ai` | 1+ on the **private** network | Gemini key |
| web | `ghcr.io/<owner>/agriculture-web` | 1+ | api (and PostgreSQL until P10) |
| PostgreSQL | managed or host install (16+) | primary + backups | — |

No Redis. PostgreSQL is the database and the job queue.

## Required configuration

| Variable | Where | Notes |
| --- | --- | --- |
| `DATABASE_URL` | api, worker, web | |
| `JWT_SECRET` | api, worker, web | ≥ 16 chars (use 32+ random bytes); identical across services while legacy routes live |
| `AI_SERVICE_TOKEN` | api, worker, ai | Shared secret for `/internal/v1/*` |
| `AI_SERVICE_URL` | api, worker | e.g. `http://ai:8000` |
| `SECRET_KEY` | ai | Django refuses to start without it in production |
| `GEMINI_API_KEY` | ai | LLM tasks return 503 (jobs retry) without it |
| `CORS_ALLOWED_ORIGINS` | api, web | The web origin(s) |
| `RUST_API_URL` | web | Turns on the strangler proxy; unset to roll back |
| `PASSWORD_HASH_ALGORITHM` | api | `bcrypt` while legacy login is live, then `argon2id` |
| `DATA_GOV_API_KEY` | web | Server-side only |
| `METRICS_TOKEN` | api | Protects `/metrics` |
| `COOKIE_SECURE` | api | Keep `true` (default) everywhere except plain-http localhost |

`api/.env.example`, `ai/.env.example` and `web/.env.example` list every variable.

## Order of operations for a release

1. Take a backup ([backup-restore.md](backup-restore.md)).
2. Run migrations once: `agriculture-api migrate`. Migrations are expand-only and safe for
   the running version.
3. Deploy `ai`, then `worker`, then `api`, then `web`. Each waits for the previous one
   to be healthy (`/internal/v1/health/`, `/health/ready`).
4. Smoke test: `GET /health/ready`, log in, `GET /api/v1/me`, and submit a
   `crop_recommendation` job with `?wait=true`.
5. Watch the alerts in [../../ops/monitoring/alerts.yml](../../ops/monitoring/alerts.yml)
   for 30 minutes.

## Bootstrap the first admin

```bash
ADMIN_PASSWORD='<strong password>' agriculture-api create-admin <username> [email]
```

The command is idempotent: it creates the account or promotes an existing one and resets
its password. It is audit-logged as `admin.bootstrap`.

## Render (current hosting of the Django service)

The Django service moved from `api/` to `ai/`. On Render:

- Set the service's **Root Directory** to `ai/`.
- Add `SECRET_KEY` and `AI_SERVICE_TOKEN`.

Without `SECRET_KEY` the new settings refuse to start.

## Rollback

- **Application:** redeploy the previous image tags. Migrations are expand-only, so older
  versions keep working.
- **Web proxy:** unset `RUST_API_URL` on web. Legacy handlers take over immediately.
- **Workers:** stopping `worker` is safe. Jobs wait as `PENDING` and resume when workers
  return.
