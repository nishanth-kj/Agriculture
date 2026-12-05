pub const AI_SERVICE_URL: &str = "http://localhost:8000";
pub const AI_SYNC_MAX_CONCURRENCY: usize = 4;
pub const AI_SYNC_TIMEOUT_MS: u64 = 20_000;
pub const AI_REQUEST_TIMEOUT_MS: u64 = 60_000;
/// Header carrying `AI_SERVICE_TOKEN` on calls to the internal AI service (ADR-0004).
pub const SERVICE_TOKEN_HEADER: &str = "x-service-token";
