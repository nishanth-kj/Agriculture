pub const APP_NAME: &str = "Agriculture API";
pub const API_VERSION_PREFIX: &str = "/v1";
pub const DEFAULT_PORT: u16 = 4000;
pub const DEFAULT_DB_POOL_SIZE: u32 = 10;

// PostgreSQL-backed queue engine defaults (no Redis — see ADR-0005).
pub const QUEUE_DEFAULT_LEASE_SECONDS: i32 = 60;
pub const QUEUE_DEFAULT_MAX_ATTEMPTS: i32 = 5;
pub const QUEUE_DEFAULT_BACKOFF_SECONDS: i32 = 10;
pub const QUEUE_POLL_INTERVAL_MS: u64 = 2000;
pub const STALE_LEASE_RECOVERY_INTERVAL_MS: u64 = 30_000;
