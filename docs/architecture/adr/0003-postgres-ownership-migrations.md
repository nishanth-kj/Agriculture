# ADR-0003: PostgreSQL ownership and migrations

- Status: Proposed
- Date: 2026-11-30
- Issues: #38

## Context

The schema is defined by Drizzle in `web/`, and `npm postinstall` runs migrate **and seed** against
whatever `DATABASE_URL` points to. Django uses SQLite and has no domain tables.

## Decision

- PostgreSQL is the only durable store. Rust owns the schema through plain SQL migrations
  (`api/migrations/V0001_<name>.sql`), embedded in the binary by `build.rs`, recorded in
  `schema_migrations` and applied at startup (`RUN_MIGRATIONS=true`) or by `worker-service migrate`. Each table is declared with `diesel::table!` in its own `api/src/models/entities/<table>_entity.rs`.
- Migration `0001_baseline` reproduces the current Drizzle schema exactly, verified by a schema diff
  against a database migrated by Drizzle. Drizzle migrations are then frozen and removed from `postinstall`.
- New columns use `timestamptz`. Existing epoch `bigint` columns are converted in a later, reversible migration.
- The soft-delete `status` int stays for compatibility; new tables use `deleted_at timestamptz`.
- Every farm-scoped table carries `farm_id` with a foreign key and index. Repositories never issue unscoped queries.
- Migrations are forward-only and stay backward-compatible for one release (expand → migrate → contract).
- If Django needs database access, it connects with a role that has `SELECT` only on what it needs and
  write access only to `job_result`.

## Consequences

- `npm install` no longer touches databases, which removes an existing footgun.
- One migration tool, and a reproducible `docker compose up` that includes Postgres.
