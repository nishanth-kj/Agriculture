pub const APP_NAME: &str = "Agriculture API";
pub const API_VERSION_PREFIX: &str = "/api/v1";
pub const DEFAULT_PORT: u16 = 4000;
pub const DEFAULT_DB_POOL_SIZE: u32 = 10;
pub const SHUTDOWN_TIMEOUT_SECONDS: u64 = 30;

// Pagination
pub const DEFAULT_PAGE_LIMIT: i64 = 20;
pub const MAX_PAGE_LIMIT: i64 = 100;
pub const MAX_SEARCH_LENGTH: usize = 50;

// PostgreSQL-backed queue engine defaults (no Redis — see ADR-0005).
pub const QUEUE_DEFAULT_LEASE_SECONDS: i32 = 60;
pub const QUEUE_DEFAULT_MAX_ATTEMPTS: i32 = 5;
pub const QUEUE_DEFAULT_BACKOFF_SECONDS: i32 = 10;
pub const QUEUE_POLL_INTERVAL_MS: u64 = 2000;
pub const STALE_LEASE_RECOVERY_INTERVAL_MS: u64 = 30_000;

// Authentication (ADR-0002)
pub const AUTH_COOKIE_NAME: &str = "token";
pub const DEFAULT_JWT_TTL_SECONDS: i64 = 7 * 24 * 3600;
pub const MIN_JWT_SECRET_LENGTH: usize = 16;
pub const MIN_PASSWORD_LENGTH: usize = 8;
pub const MAX_PASSWORD_LENGTH: usize = 128;
pub const DEFAULT_LOGIN_RATE_PER_MINUTE: u32 = 10;

// Status codes shared with the legacy schema (`status` columns).
pub const STATUS_ACTIVE: i32 = 1;
pub const STATUS_INACTIVE: i32 = 0;

// Internal AI service (ADR-0004)
pub const DEFAULT_AI_SERVICE_URL: &str = "http://localhost:8000";
pub const DEFAULT_AI_SYNC_MAX_CONCURRENCY: usize = 4;
pub const DEFAULT_AI_SYNC_TIMEOUT_MS: u64 = 20_000;
pub const DEFAULT_AI_REQUEST_TIMEOUT_MS: u64 = 60_000;
pub const SERVICE_TOKEN_HEADER: &str = "x-service-token";

// Scheduler (ADR-0006)
pub const SCHEDULER_TICK_MS: u64 = 5_000;
/// Arbitrary constant key for `pg_try_advisory_xact_lock` ("AGRISCHD").
pub const SCHEDULER_ADVISORY_LOCK_KEY: i64 = 0x4147_5249_5343_4844;
pub const QUEUE_MAX_BACKOFF_SECONDS: i64 = 3600;
