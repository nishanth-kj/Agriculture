# ADR-0006: Rust-owned durable scheduler

- Status: Proposed
- Date: 2026-11-30
- Issues: #42

## Context

There are no scheduled tasks today. Planned uses: farmer reminders (sowing, irrigation, spraying,
harvest), weather and market data refresh, cleanup, and the job reconciler.

## Decision

- Tables `schedule` (id, kind, cron or interval, timezone, payload, enabled, next_run_at) and
  `schedule_run` (schedule_id, fire_time, job_id, status) with `UNIQUE(schedule_id, fire_time)`.
- Leader election with `pg_try_advisory_lock`. The leader polls due schedules every few seconds and
  creates their jobs in the same transaction that advances `next_run_at`.
- Misfire policy per schedule: `skip`, `run_once` or `catch_up(max)`.

## Alternatives considered

- **OS cron or Kubernetes CronJob**: no per-farm schedules and no visibility into runs.
- **`tokio-cron-scheduler` alone**: in-memory only, and fires duplicates across instances.

## Consequences

Schedules survive restarts, and multiple replicas never fire the same schedule twice.
