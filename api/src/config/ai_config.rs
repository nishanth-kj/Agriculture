use crate::config::ConfigError;
use crate::utils::{EnvReader, SecretString};

pub const AI_SERVICE_URL: &str = "http://localhost:8000";
pub const AI_SYNC_MAX_CONCURRENCY: usize = 4;
pub const AI_SYNC_TIMEOUT_MS: u64 = 20_000;
pub const AI_REQUEST_TIMEOUT_MS: u64 = 60_000;
/// Header carrying `AI_SERVICE_TOKEN` on calls to the internal AI service (ADR-0004).
pub const SERVICE_TOKEN_HEADER: &str = "x-service-token";

/// `AI_SERVICE_URL` without a trailing `/`, default [`AI_SERVICE_URL`].
pub fn resolve_ai_service_url(env: &EnvReader) -> String {
    env.string_or("AI_SERVICE_URL", AI_SERVICE_URL)
        .trim_end_matches('/')
        .to_string()
}

/// `AI_SERVICE_TOKEN`: shared secret for the internal AI service. No default.
pub fn resolve_ai_service_token(env: &EnvReader) -> Option<SecretString> {
    env.optional("AI_SERVICE_TOKEN").map(SecretString::new)
}

/// `AI_SYNC_MAX_CONCURRENCY`, default [`AI_SYNC_MAX_CONCURRENCY`].
pub fn resolve_ai_sync_max_concurrency(env: &EnvReader) -> Result<usize, ConfigError> {
    env.parse_or("AI_SYNC_MAX_CONCURRENCY", AI_SYNC_MAX_CONCURRENCY)
}

/// `AI_SYNC_TIMEOUT_MS`, default [`AI_SYNC_TIMEOUT_MS`].
pub fn resolve_ai_sync_timeout_ms(env: &EnvReader) -> Result<u64, ConfigError> {
    env.parse_or("AI_SYNC_TIMEOUT_MS", AI_SYNC_TIMEOUT_MS)
}

/// `AI_REQUEST_TIMEOUT_MS`, default [`AI_REQUEST_TIMEOUT_MS`].
pub fn resolve_ai_request_timeout_ms(env: &EnvReader) -> Result<u64, ConfigError> {
    env.parse_or("AI_REQUEST_TIMEOUT_MS", AI_REQUEST_TIMEOUT_MS)
}
