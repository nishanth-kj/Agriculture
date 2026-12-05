use crate::config::ConfigError;
use crate::utils::EnvReader;

pub const APP_NAME: &str = "Agriculture API";
pub const API_VERSION_PREFIX: &str = "/api/v1";
pub const SHUTDOWN_TIMEOUT_SECONDS: u64 = 30;

pub const PORT: u16 = 8080;
pub const RUN_MIGRATIONS: bool = true;
/// Create demo data from SEED_* values on startup (local development only).
pub const SEED: bool = false;
/// Show developer links (API docs, OpenAPI spec, endpoint list) on the home page.
pub const DEBUG: bool = false;
pub const CORS_ALLOWED_ORIGINS: &str = "http://localhost:3000";

// Pagination
pub const DEFAULT_PAGE_LIMIT: i64 = 20;
pub const MAX_PAGE_LIMIT: i64 = 100;
pub const MAX_SEARCH_LENGTH: usize = 50;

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
