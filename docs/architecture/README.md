# Architecture

Architecture baseline and decisions for the platform modernization epic
([#34](https://github.com/nishanth-kj/Agriculture/issues/34)), delivered under
[#35](https://github.com/nishanth-kj/Agriculture/issues/35).

| Document | Purpose |
| --- | --- |
| [01-current-state.md](01-current-state.md) | Source-linked inventory of the legacy system, plus the legacy → target parity map |
| [02-target-architecture.md](02-target-architecture.md) | Target design, service boundaries, data ownership, job flow |
| [03-migration-plan.md](03-migration-plan.md) | Phases with status, dependency graph, exit gates, rollback, risks |
| [04-backlog.md](04-backlog.md) | Security issues, bugs and technical debt, with status |
| [05-issue-traceability.md](05-issue-traceability.md) | Status of every sub-issue (#35–#50), acceptance evidence, and deviations |
| [06-threat-model.md](06-threat-model.md) | STRIDE threat model and residual risks (#37) |
| [07-test-strategy.md](07-test-strategy.md) | Test matrix, quality gates, baseline numbers (#45) |
| [08-observability.md](08-observability.md) | Logs, metrics, alerts, redaction policy (#44) |
| [09-rollout-and-acceptance.md](09-rollout-and-acceptance.md) | Staged rollout, rollback, farmer acceptance journeys, definition of done (#48) |

Related: [API guide](../api.md), [internal AI contract](../contracts/ai-internal-v1.md),
[AI models](../ai-models.md), [runbooks](../runbooks), [release process](../release.md),
[roadmap](../roadmap.md).

## Architecture Decision Records

| ADR | Decision | Status |
| --- | --- | --- |
| [0001](adr/0001-rust-actix-public-api.md) | Rust + Actix Web is the single public API | Proposed (implemented) |
| [0002](adr/0002-authn-authz.md) | Authentication and farm-scoped authorization | Proposed (implemented with noted deviations) |
| [0003](adr/0003-postgres-ownership-migrations.md) | PostgreSQL ownership and migrations | Proposed (implemented) |
| [0004](adr/0004-django-internal-ai-service.md) | Django becomes an internal AI/ML service | Proposed (implemented; legacy routes until P10) |
| [0005](adr/0005-async-jobs-redis-optional.md) | Durable jobs on a PostgreSQL queue (no Redis) | Proposed (implemented) |
| [0006](adr/0006-rust-scheduler.md) | Rust-owned durable scheduler | Proposed (implemented) |
| [0007](adr/0007-deployment-and-config.md) | Deployment, configuration and secrets | Proposed (implemented) |
| [0008](adr/0008-incremental-migration.md) | Incremental (strangler) migration | Proposed (in progress: stages in 09) |

New ADRs copy [adr/0000-template.md](adr/0000-template.md). An ADR moves to **Accepted**
once it has been reviewed on its pull request; "implemented" means the code exists on the
branch, not that the review happened.
