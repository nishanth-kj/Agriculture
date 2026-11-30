use std::env;

use thiserror::Error;

use crate::constants::{
    DEFAULT_DB_POOL_SIZE, DEFAULT_PORT, QUEUE_DEFAULT_LEASE_SECONDS, QUEUE_POLL_INTERVAL_MS,
};

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("required environment variable `{0}` is not set")]
    Missing(&'static str),
    #[error("environment variable `{name}` has an invalid value `{value}`")]
    Invalid { name: &'static str, value: String },
}

/// Process configuration, read once from the environment at startup.
///
/// Unlike Post-Board, there are no hard-coded fallback secrets: a missing required
/// value stops the process instead of silently running with an insecure default.
#[derive(Clone, Debug)]
pub struct AppConfig {
    pub port: u16,
    pub database_url: String,
    pub db_pool_size: u32,
    pub run_migrations: bool,
    pub cors_allowed_origins: Vec<String>,
    pub worker_id: String,
    pub worker_concurrency: usize,
    pub poll_interval_ms: u64,
    pub heartbeat_interval_ms: u64,
    pub lease_duration_seconds: i32,
}

impl AppConfig {
    /// Loads `.env` (if present) and then reads the process environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        dotenvy::dotenv().ok();
        Self::from_lookup(|key| env::var(key).ok())
    }

    /// Builds the config from any key lookup; used directly by tests.
    pub fn from_lookup<F>(get: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let database_url = get("DATABASE_URL")
            .filter(|v| !v.trim().is_empty())
            .ok_or(ConfigError::Missing("DATABASE_URL"))?;

        let cors_allowed_origins = get("CORS_ALLOWED_ORIGINS")
            .unwrap_or_else(|| "http://localhost:3000".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let worker_id = get("WORKER_ID")
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| {
                format!(
                    "agri-worker-{}",
                    &uuid::Uuid::new_v4().simple().to_string()[..8]
                )
            });

        Ok(Self {
            port: parse(&get, "PORT", DEFAULT_PORT)?,
            database_url,
            db_pool_size: parse(&get, "DB_POOL_SIZE", DEFAULT_DB_POOL_SIZE)?,
            run_migrations: parse(&get, "RUN_MIGRATIONS", true)?,
            cors_allowed_origins,
            worker_id,
            worker_concurrency: parse(&get, "WORKER_CONCURRENCY", 4)?,
            poll_interval_ms: parse(&get, "POLL_INTERVAL_MS", QUEUE_POLL_INTERVAL_MS)?,
            heartbeat_interval_ms: parse(&get, "HEARTBEAT_INTERVAL_MS", 10_000)?,
            lease_duration_seconds: parse(
                &get,
                "LEASE_DURATION_SECONDS",
                QUEUE_DEFAULT_LEASE_SECONDS,
            )?,
        })
    }
}

fn parse<F, T>(get: &F, name: &'static str, default: T) -> Result<T, ConfigError>
where
    F: Fn(&str) -> Option<String>,
    T: std::str::FromStr,
{
    match get(name).filter(|v| !v.trim().is_empty()) {
        None => Ok(default),
        Some(value) => value
            .trim()
            .parse()
            .map_err(|_| ConfigError::Invalid { name, value }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |k| map.get(k).cloned()
    }

    #[test]
    fn missing_database_url_is_an_error() {
        let err = AppConfig::from_lookup(lookup(&[])).unwrap_err();
        assert!(matches!(err, ConfigError::Missing("DATABASE_URL")));
    }

    #[test]
    fn defaults_apply_when_optional_values_absent() {
        let cfg = AppConfig::from_lookup(lookup(&[("DATABASE_URL", "postgres://x")])).unwrap();
        assert_eq!(cfg.port, DEFAULT_PORT);
        assert!(cfg.run_migrations);
        assert_eq!(cfg.cors_allowed_origins, vec!["http://localhost:3000"]);
        assert!(cfg.worker_id.starts_with("agri-worker-"));
    }

    #[test]
    fn invalid_number_is_reported() {
        let err =
            AppConfig::from_lookup(lookup(&[("DATABASE_URL", "postgres://x"), ("PORT", "abc")]))
                .unwrap_err();
        assert!(matches!(err, ConfigError::Invalid { name: "PORT", .. }));
    }

    #[test]
    fn cors_origins_are_split_and_trimmed() {
        let cfg = AppConfig::from_lookup(lookup(&[
            ("DATABASE_URL", "postgres://x"),
            (
                "CORS_ALLOWED_ORIGINS",
                "https://a.example, https://b.example ,",
            ),
        ]))
        .unwrap();
        assert_eq!(
            cfg.cors_allowed_origins,
            vec!["https://a.example", "https://b.example"]
        );
    }
}
