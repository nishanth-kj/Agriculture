# Agriculture API (Rust)

The public REST API and background worker for the Agriculture platform:

- Actix Web 4, Diesel 2 (r2d2) and PostgreSQL
- the same crate layout as the Post-Board project
- design decisions in [docs/architecture](../docs/architecture/README.md); client-facing
  guide in [docs/api.md](../docs/api.md)

## Commands

One binary, `agriculture-api`; the first argument picks what it runs.

| Command | Purpose |
| --- | --- |
| `agriculture-api` or `agriculture-api serve` | HTTP server (default `cargo run`) |
| `agriculture-api worker` | Job workers (`FOR UPDATE SKIP LOCKED`), lease sweeper and scheduler |
| `agriculture-api migrate` | Apply pending SQL migrations and exit |
| `agriculture-api create-admin <username> [email]` | Create or promote a platform admin; password from `ADMIN_PASSWORD` |

## Layout

```text
api/
├── Cargo.toml, build.rs        # build.rs embeds migrations/*.sql; links libpq on Windows (PostgreSQL 16–18)
├── migrations/                 # V0001_<name>.sql files
├── tests/                      # HTTP + PostgreSQL integration tests (one throwaway DB per test)
└── src/
    ├── config/                 # all settings: defaults + resolve_* per area (app, database, jwt, ai, worker)
    ├── constants/              # domain enums, one file each (define_code_value_enum!)
    ├── controllers/            # Actix routes + OpenAPI annotations (one module per resource)
    ├── exceptions/             # AppException (HTTP errors), AiError, database error conversions
    ├── models/
    │   ├── database/           # one file per table: diesel::table! + row structs
    │   ├── request/            # one file per request body / query (with its validation)
    │   └── response/           # one file per response body
    ├── services/               # <name>_service.rs: one trait per service (signatures only)
    │   └── impl/               # <name>_service_impl.rs: the implementations
    ├── template/               # static HTML served by the API (Swagger UI)
    ├── utils/                  # db pool, migration runner, job queue SQL, job types, pagination/,
    │                           # EnvReader, BaseEnum + enum macro, AuthUser extractor, rate limiter,
    │                           # JWT, passwords, validators, metrics, telemetry
    ├── lib.rs                  # module tree shared by the binary and the tests
    └── main.rs                 # command dispatch: serve, worker, migrate, create-admin
```

## Run locally

```bash
cp .env.example .env          # DATABASE_URL, JWT_SECRET, AI_SERVICE_TOKEN (see comments)
cargo run                     # http://localhost:4000, applies migrations
cargo run -- worker           # job workers + scheduler
```

Or start the whole stack from the repository root with `docker compose up --build`.
Containers connect to the PostgreSQL installed on the host through
`host.docker.internal`.

Runtime behaviour:

- Every response carries an `x-request-id` header.
- Logs are plain text with one access line per request, `[GET] /path -> 200 (3ms) rid=<id>` (`LOG_FORMAT=json` for log collectors).
- Errors are RFC 9457 `application/problem+json`.
- On SIGINT/SIGTERM the API gives in-flight requests 30 s to finish. Workers stop
  claiming new jobs and drain the running ones; anything unfinished is recovered by lease
  expiry.

## Migrations

Migrations are plain SQL files in [migrations/](migrations), one file per version:

```text
migrations/V0001_legacy_baseline.sql
migrations/V0002_farms_auth_audit.sql
migrations/V0003_jobs.sql
migrations/V0004_schedules_notifications.sql
```

`build.rs` embeds every `migrations/*.sql` file into both binaries, and
[src/utils/migrate.rs](src/utils/migrate.rs) applies the pending ones in file-name order,
each in its own transaction. Applied versions are recorded in `schema_migrations`.

- `cargo run` (the API) applies pending migrations on start when `RUN_MIGRATIONS=true`.
- `agriculture-api migrate` applies them and exits. Use this for releases.

To add a migration, create the next file (`V0005_<name>.sql`) by hand. There are no down
files. Keep changes expand-only: add things, and never drop or rename in the same
release. Never edit a file that has already been applied; add a new one. Update
the table in `src/models/database/<table>.rs` to match.

A file can also be run directly against a scratch database:

```bash
psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f migrations/V0001_legacy_baseline.sql
```

Running a file directly does not record it in `schema_migrations`, so use the binaries
for any shared database.

Databases migrated before this layout have their history in diesel's
`__diesel_schema_migrations`; the first run copies it into `schema_migrations`, so
nothing is re-applied.

## Endpoints

| Area | Paths |
| --- | --- |
| Health and metrics | `GET /health/live`, `GET /health/ready`, `GET /metrics` |
| Docs | `GET /api/v1/openapi.json`, `GET /api/v1/docs` |
| Auth and me | `/api/v1/auth/{register,login,logout}`, `/api/v1/me`, `/api/v1/me/password`, `/api/v1/me/notifications` |
| Farms | `/api/v1/farms`, `/api/v1/farms/{id}`, `…/members`, `…/dashboard` |
| Farm data | `…/inventory`, `…/soil-tests`, `…/crop-predictions`, `…/schedules` |
| Jobs | `POST /api/v1/jobs[?wait=true]`, `GET /api/v1/jobs`, `/api/v1/jobs/types`, `/api/v1/jobs/{id}`, `/api/v1/jobs/{id}/cancel` |
| Admin | `/api/v1/admin/{workers,dashboard,audit-logs}` |
| Reference | `GET /api/v1/reference/crops` |

## Checks

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
TEST_DATABASE_URL=postgresql://postgres:<pw>@localhost:5432/postgres cargo test
```

`TEST_DATABASE_URL` may be any database on a server where the user can `CREATE DATABASE`.
Each integration test creates its own database and drops it afterwards. Without the
variable, those tests print a notice and are skipped.
