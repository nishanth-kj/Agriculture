use std::time::Duration;

use crate::config::ConfigError;
use crate::utils::EnvReader;

/// Runtime settings for the job worker loops (built from `AppConfig`).
#[derive(Debug, Clone)]
pub struct WorkerSettings {
    pub worker_id: String,
    pub concurrency: usize,
    pub poll_interval: Duration,
    pub heartbeat_interval: Duration,
    pub lease_seconds: i32,
    /// Upper bound for one AI call.
    pub job_timeout: Duration,
    /// How long shutdown waits for in-flight jobs.
    pub drain_timeout: Duration,
}

pub const WORKER_ID_PREFIX: &str = "agri-worker-";
pub const WORKER_CONCURRENCY: usize = 4;
pub const POLL_INTERVAL_MS: u64 = 2_000;
pub const HEARTBEAT_INTERVAL_MS: u64 = 10_000;
pub const LEASE_DURATION_SECONDS: i32 = 60;
pub const SCHEDULER_ENABLED: bool = true;
pub const SCHEDULER_TICK_MS: u64 = 5_000;

// PostgreSQL-backed queue (no Redis, ADR-0005) and scheduler (ADR-0006).
pub const QUEUE_DEFAULT_BACKOFF_SECONDS: i32 = 10;
pub const QUEUE_MAX_BACKOFF_SECONDS: i64 = 3600;
pub const STALE_LEASE_RECOVERY_INTERVAL_MS: u64 = 30_000;
/// Arbitrary constant key for `pg_try_advisory_xact_lock` ("AGRISCHD").
pub const SCHEDULER_ADVISORY_LOCK_KEY: i64 = 0x4147_5249_5343_4844;

/// `WORKER_ID`, default [`WORKER_ID_PREFIX`] plus a random suffix.
pub fn resolve_worker_id(env: &EnvReader) -> String {
    env.optional("WORKER_ID").unwrap_or_else(|| {
        format!(
            "{WORKER_ID_PREFIX}{}",
            &uuid::Uuid::new_v4().simple().to_string()[..8]
        )
    })
}

/// `WORKER_CONCURRENCY`, default [`WORKER_CONCURRENCY`].
pub fn resolve_worker_concurrency(env: &EnvReader) -> Result<usize, ConfigError> {
    env.parse_or("WORKER_CONCURRENCY", WORKER_CONCURRENCY)
}

/// `POLL_INTERVAL_MS`, default [`POLL_INTERVAL_MS`].
pub fn resolve_poll_interval_ms(env: &EnvReader) -> Result<u64, ConfigError> {
    env.parse_or("POLL_INTERVAL_MS", POLL_INTERVAL_MS)
}

/// `HEARTBEAT_INTERVAL_MS`, default [`HEARTBEAT_INTERVAL_MS`].
pub fn resolve_heartbeat_interval_ms(env: &EnvReader) -> Result<u64, ConfigError> {
    env.parse_or("HEARTBEAT_INTERVAL_MS", HEARTBEAT_INTERVAL_MS)
}

/// `LEASE_DURATION_SECONDS`, default [`LEASE_DURATION_SECONDS`].
pub fn resolve_lease_duration_seconds(env: &EnvReader) -> Result<i32, ConfigError> {
    env.parse_or("LEASE_DURATION_SECONDS", LEASE_DURATION_SECONDS)
}

/// `SCHEDULER_ENABLED`, default [`SCHEDULER_ENABLED`].
pub fn resolve_scheduler_enabled(env: &EnvReader) -> Result<bool, ConfigError> {
    env.parse_or("SCHEDULER_ENABLED", SCHEDULER_ENABLED)
}

/// `SCHEDULER_TICK_MS`, default [`SCHEDULER_TICK_MS`].
pub fn resolve_scheduler_tick_ms(env: &EnvReader) -> Result<u64, ConfigError> {
    env.parse_or("SCHEDULER_TICK_MS", SCHEDULER_TICK_MS)
}
