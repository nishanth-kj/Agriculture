use crate::config::ConfigError;
use crate::utils::EnvReader;

pub const DB_POOL_SIZE: u32 = 10;

/// `DATABASE_URL`. Required: there is no default connection string.
pub fn resolve_database_url(env: &EnvReader) -> Result<String, ConfigError> {
    env.required("DATABASE_URL")
}

/// `DB_POOL_SIZE`, default [`DB_POOL_SIZE`].
pub fn resolve_db_pool_size(env: &EnvReader) -> Result<u32, ConfigError> {
    env.parse_or("DB_POOL_SIZE", DB_POOL_SIZE)
}
