use crate::config::ConfigError;
use crate::utils::{EnvReader, SecretString};

pub const APP_NAME: &str = "Agriculture API";
pub const API_VERSION_PREFIX: &str = "/api/v1";
pub const SHUTDOWN_TIMEOUT_SECONDS: u64 = 30;

pub const PORT: u16 = 4000;
pub const RUN_MIGRATIONS: bool = true;
pub const CORS_ALLOWED_ORIGINS: &str = "http://localhost:3000";

// Pagination
pub const DEFAULT_PAGE_LIMIT: i64 = 20;
pub const MAX_PAGE_LIMIT: i64 = 100;
pub const MAX_SEARCH_LENGTH: usize = 50;

/// `PORT`, default [`PORT`].
pub fn resolve_port(env: &EnvReader) -> Result<u16, ConfigError> {
    env.parse_or("PORT", PORT)
}

/// `RUN_MIGRATIONS`, default [`RUN_MIGRATIONS`].
pub fn resolve_run_migrations(env: &EnvReader) -> Result<bool, ConfigError> {
    env.parse_or("RUN_MIGRATIONS", RUN_MIGRATIONS)
}

/// `CORS_ALLOWED_ORIGINS` (comma-separated), default [`CORS_ALLOWED_ORIGINS`].
/// `*` is rejected because the API uses credentialed (cookie) requests.
pub fn resolve_cors_allowed_origins(env: &EnvReader) -> Result<Vec<String>, ConfigError> {
    let origins = env.list_or("CORS_ALLOWED_ORIGINS", CORS_ALLOWED_ORIGINS);
    if origins.iter().any(|o| o == "*") {
        return Err(ConfigError::Invalid {
            name: "CORS_ALLOWED_ORIGINS",
            value: "*".to_string(),
        });
    }
    Ok(origins)
}

/// `METRICS_TOKEN`: bearer token required by `/metrics` when set. No default.
pub fn resolve_metrics_token(env: &EnvReader) -> Option<SecretString> {
    env.optional("METRICS_TOKEN").map(SecretString::new)
}
