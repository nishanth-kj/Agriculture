# Architecture

Architecture baseline and decisions for the platform modernization epic
([#34](https://github.com/nishanth-kj/Agriculture/issues/34)), delivered under
[#35](https://github.com/nishanth-kj/Agriculture/issues/35).

| Document | Purpose |
|---|---|
| [01-current-state.md](01-current-state.md) | Source-linked inventory of what exists today, plus the legacy → target parity map |
| [02-target-architecture.md](02-target-architecture.md) | Target design, service boundaries, data ownership, job flow |
| [03-migration-plan.md](03-migration-plan.md) | Phases, dependency graph, exit gates, rollback, risks |
| [04-backlog.md](04-backlog.md) | Prioritized security issues, bugs and technical debt |
| [05-issue-traceability.md](05-issue-traceability.md) | Status of every sub-issue (#35–#50), acceptance evidence, and deviations |

## Architecture Decision Records

| ADR | Decision | Status |
|---|---|---|
| [0001](adr/0001-rust-actix-public-api.md) | Rust + Actix Web is the single public API | Proposed |
| [0002](adr/0002-authn-authz.md) | Authentication and farm-scoped authorization | Proposed |
| [0003](adr/0003-postgres-ownership-migrations.md) | PostgreSQL ownership and migrations | Proposed |
| [0004](adr/0004-django-internal-ai-service.md) | Django becomes an internal AI/ML service | Proposed |
| [0005](adr/0005-async-jobs-redis-optional.md) | Durable jobs on a PostgreSQL queue (no Redis) | Proposed |
| [0006](adr/0006-rust-scheduler.md) | Rust-owned durable scheduler | Proposed |
| [0007](adr/0007-deployment-and-config.md) | Deployment, configuration and secrets | Proposed |
| [0008](adr/0008-incremental-migration.md) | Incremental (strangler) migration | Proposed |

New ADRs copy [adr/0000-template.md](adr/0000-template.md). An ADR moves to **Accepted** once it has
been reviewed on its pull request.
