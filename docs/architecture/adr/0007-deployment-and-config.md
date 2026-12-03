# ADR-0007: Deployment, configuration and secrets

- Status: Proposed
- Date: 2026-11-30
- Issues: #46, #50

## Context

`docker-compose.yml` runs only `api` and `web`, with no database, no healthchecks and `DEBUG=1`.
There is no CI. Django falls back to an insecure default `SECRET_KEY`, and the data.gov.in key is
exposed to the browser through `NEXT_PUBLIC_DATA_GOV_API_KEY`.

## Decision

- One image per service: `api` (Rust; runs `agriculture-api` (`serve`) or `agriculture-api worker`), `ai` (Django), `web` (Next.js standalone).
- `docker-compose.yml` for local development runs `api`, `worker`, `ai` and `web`. PostgreSQL is the server
  installed on the developer machine (reached via `host.docker.internal`), not a container; there is no Redis
  ([ADR-0005](0005-async-jobs-redis-optional.md)). All services get healthchecks and
  `depends_on: condition: service_healthy`.
- Configuration comes only from environment variables and is validated at startup. A service refuses to
  start when a secret is missing; there are no insecure defaults.
- No secrets in `NEXT_PUBLIC_*`. Third-party API keys (data.gov.in, Gemini) live only on the server side.
- Health endpoints: `/health/live` and `/health/ready` (ready requires PostgreSQL).
- CI on GitHub Actions: format, lint, test and build for each service; `cargo audit`, `pip-audit` and
  `npm audit`; a migration check against an ephemeral Postgres; image builds. The release flow is defined in #50.

## Consequences

- Local setup becomes a single `docker compose up`.
- Deployments fail fast on misconfiguration instead of running with unsafe defaults.
