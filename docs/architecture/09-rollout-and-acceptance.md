# Rollout and Acceptance

> Part of [#48](https://github.com/nishanth-kj/Agriculture/issues/48). Strategy:
> [ADR-0008](adr/0008-incremental-migration.md) (strangler). Updated 2026-11-30.

## Stages

Each stage is reversible with one configuration change. Nothing in a stage deletes data.

| Stage | Change | Verify | Roll back |
| --- | --- | --- | --- |
| 0. Prepare | Back up the database. Set `JWT_SECRET` (same on web and api), `AI_SERVICE_TOKEN`, Django `SECRET_KEY`, and the Render root dir `ai/`. Keep `PASSWORD_HASH_ALGORITHM=bcrypt` | Backup restore drill passes | — |
| 1. Schema | `worker-service migrate`: baseline (no-op on the Drizzle database), farms and memberships backfill, jobs, schedules | `__diesel_schema_migrations` has 5 rows; every farmer has a farm; legacy pages still work | Migrations are expand-only; restore only if the backfill is wrong |
| 2. Rust live, dark | Deploy api, worker and ai; web unchanged | `/health/ready`; smoke test login and job; alerts quiet for 24 h | Stop the new services |
| 3. Proxy on | Set `RUST_API_URL` on web: auth, inventory, soil, dashboard, pest and chat go to Rust | Farmer journeys below; 5xx < 1%; no rise in support reports for 7 days | Unset `RUST_API_URL` |
| 4. Native auth | `PASSWORD_HASH_ALGORITHM=argon2id` (bcrypt hashes upgrade on login) | Login success rate unchanged | Set it back to bcrypt (argon2 hashes keep verifying in Rust) |
| 5. Cutover (P10) | Remove the legacy Next.js handlers and the Django public routes; close port 8000; drop the `web` DATABASE_URL | All journeys pass with the legacy code removed | Previous release images |

## Farmer journeys (acceptance tests)

Each journey runs on the web app and on Android, against staging, before stages 3 and 5.

1. Register, which creates a default farm; log out; log in again.
2. Add, edit, search and delete an inventory item. The dashboard totals change to match.
3. Enter a soil test and see the fertility class. The test appears in the history.
4. Ask for crop-yield advice using the latest soil test. The prediction is stored.
5. Describe a pest problem and get the prediction, prevention and treatment.
6. An owner invites a worker. The worker can view inventory but cannot edit it (403).
7. An admin creates and deactivates a worker account. The deactivated account cannot log
   in.
8. Create a daily reminder schedule. Members receive the notification.
9. On Android, go offline, add inventory, come back online. The item appears exactly once.

## Global definition of done (epic #34)

| Criterion | State |
| --- | --- |
| Single public API (Rust) with versioned contract and docs | Done: `/api/v1`, OpenAPI, [api.md](../api.md) |
| Farm-scoped authorization with audit | Done; see [06-threat-model.md](06-threat-model.md) for deviations |
| PostgreSQL owned by Rust migrations | Done; schema gate in CI |
| AI behind an internal, authenticated service | Done; the legacy public routes close at stage 5 |
| Durable jobs and scheduler without Redis | Done; tested under concurrency |
| Clients on the contract | Web proxy and typed client done; Android API layer done, with WebView screens (native screens per [roadmap.md](../roadmap.md)) |
| Observability, CI/CD, backups, runbooks | Done; see [08](08-observability.md), [07](07-test-strategy.md), [runbooks](../runbooks) |
| Stage 3–5 executed in production | **Pending.** Needs the deployment environment and the owner's go-ahead |
