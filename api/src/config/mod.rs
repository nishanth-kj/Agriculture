//! Process configuration.
//!
//! Each file holds the named defaults for one area (`app_config`, `database_config`,
//! `jwt_config`, `ai_config`, `market_config`, `seed_config`, `worker_config`). [`AppConfig::from_env`] reads
//! every variable directly through [`EnvReader`]; only values that need validation
//! (`JWT_SECRET`, `CORS_ALLOWED_ORIGINS`, `PASSWORD_HASH_ALGORITHM`, `WORKER_ID`) keep a
//! `resolve_*` function.
//!
//! There are no default secrets: a missing `DATABASE_URL` or `JWT_SECRET` stops the
//! process instead of running with an insecure fallback.

pub mod ai_config;
pub mod app_config;
pub mod database_config;
pub mod jwt_config;
pub mod market_config;
pub mod seed_config;
pub mod worker_config;

use std::fmt;

use thiserror::Error;

use crate::constants::PasswordAlgorithm;
use crate::utils::{EnvReader, SecretString};

pub use ai_config::*;
pub use app_config::*;
pub use database_config::*;
pub use jwt_config::*;
pub use market_config::*;
pub use seed_config::*;
pub use worker_config::*;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("required environment variable `{0}` is not set")]
    Missing(&'static str),
    #[error("environment variable `{name}` has an invalid value `{value}`")]
    Invalid { name: &'static str, value: String },
    #[error("environment variable `{0}` is too short (minimum {1} characters)")]
    TooShort(&'static str, usize),
}

/// Process configuration, read once from the environment at startup.
#[derive(Clone)]
pub struct AppConfig {
    pub port: u16,
    pub database_url: String,
    pub db_pool_size: u32,
    pub run_migrations: bool,
    pub seed: bool,
    pub debug: bool,
    pub cors_allowed_origins: Vec<String>,

    pub jwt_secret: SecretString,
    pub jwt_ttl_seconds: i64,
    pub cookie_secure: bool,
    pub password_algorithm: PasswordAlgorithm,
    pub login_rate_per_minute: u32,
    /// Bearer token required by `/metrics` when set.
    pub metrics_token: Option<SecretString>,

    pub ai_service_url: String,
    pub ai_service_token: Option<SecretString>,
    pub ai_sync_max_concurrency: usize,
    pub ai_sync_timeout_ms: u64,
    pub ai_request_timeout_ms: u64,

    pub data_gov_api_key: Option<SecretString>,

    pub worker_id: String,
    pub worker_concurrency: usize,
    pub poll_interval_ms: u64,
    pub heartbeat_interval_ms: u64,
    pub lease_duration_seconds: i32,
    pub scheduler_enabled: bool,
    pub scheduler_tick_ms: u64,
}

impl fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppConfig")
            .field("port", &self.port)
            .field(
                "database_url",
                &crate::utils::telemetry::redact_url_credentials(&self.database_url),
            )
            .field("db_pool_size", &self.db_pool_size)
            .field("run_migrations", &self.run_migrations)
            .field("seed", &self.seed)
            .field("debug", &self.debug)
            .field("cors_allowed_origins", &self.cors_allowed_origins)
            .field("jwt_secret", &self.jwt_secret)
            .field("jwt_ttl_seconds", &self.jwt_ttl_seconds)
            .field("cookie_secure", &self.cookie_secure)
            .field("password_algorithm", &self.password_algorithm)
            .field("login_rate_per_minute", &self.login_rate_per_minute)
            .field("metrics_token", &self.metrics_token)
            .field("ai_service_url", &self.ai_service_url)
            .field("ai_service_token", &self.ai_service_token)
            .field("ai_sync_max_concurrency", &self.ai_sync_max_concurrency)
            .field("ai_sync_timeout_ms", &self.ai_sync_timeout_ms)
            .field("ai_request_timeout_ms", &self.ai_request_timeout_ms)
            .field("data_gov_api_key", &self.data_gov_api_key)
            .field("worker_id", &self.worker_id)
            .field("worker_concurrency", &self.worker_concurrency)
            .field("poll_interval_ms", &self.poll_interval_ms)
            .field("heartbeat_interval_ms", &self.heartbeat_interval_ms)
            .field("lease_duration_seconds", &self.lease_duration_seconds)
            .field("scheduler_enabled", &self.scheduler_enabled)
            .field("scheduler_tick_ms", &self.scheduler_tick_ms)
            .finish()
    }
}

impl AppConfig {
    /// Loads `.env` (if present) and then reads the process environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        dotenvy::dotenv().ok();
        Self::from_reader(&EnvReader::process())
    }

    /// Builds the config from any key lookup; used directly by tests.
    pub fn from_lookup<F>(get: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String> + 'static,
    {
        Self::from_reader(&EnvReader::from_lookup(get))
    }

    fn from_reader(env: &EnvReader) -> Result<Self, ConfigError> {
        Ok(Self {
            port: env.parse_or("PORT", PORT)?,
            database_url: env.required("DATABASE_URL")?,
            db_pool_size: env.parse_or("DB_POOL_SIZE", DB_POOL_SIZE)?,
            run_migrations: env.parse_or("RUN_MIGRATIONS", RUN_MIGRATIONS)?,
            seed: env.parse_or("SEED", SEED)?,
            debug: env.parse_or("DEBUG", DEBUG)?,
            cors_allowed_origins: app_config::resolve_cors_allowed_origins(env)?,

            jwt_secret: jwt_config::resolve_jwt_secret(env)?,
            jwt_ttl_seconds: env.parse_or("JWT_TTL_SECONDS", JWT_TTL_SECONDS)?,
            cookie_secure: env.parse_or("COOKIE_SECURE", COOKIE_SECURE)?,
            password_algorithm: jwt_config::resolve_password_algorithm(env)?,
            login_rate_per_minute: env.parse_or("LOGIN_RATE_PER_MINUTE", LOGIN_RATE_PER_MINUTE)?,
            metrics_token: env.optional("METRICS_TOKEN").map(SecretString::new),

            ai_service_url: env
                .string_or("AI_SERVICE_URL", AI_SERVICE_URL)
                .trim_end_matches('/')
                .to_string(),
            ai_service_token: env.optional("AI_SERVICE_TOKEN").map(SecretString::new),
            ai_sync_max_concurrency: env
                .parse_or("AI_SYNC_MAX_CONCURRENCY", AI_SYNC_MAX_CONCURRENCY)?,
            ai_sync_timeout_ms: env.parse_or("AI_SYNC_TIMEOUT_MS", AI_SYNC_TIMEOUT_MS)?,
            ai_request_timeout_ms: env.parse_or("AI_REQUEST_TIMEOUT_MS", AI_REQUEST_TIMEOUT_MS)?,

            data_gov_api_key: env.optional("DATA_GOV_API_KEY").map(SecretString::new),

            worker_id: worker_config::resolve_worker_id(env),
            worker_concurrency: env.parse_or("WORKER_CONCURRENCY", WORKER_CONCURRENCY)?,
            poll_interval_ms: env.parse_or("POLL_INTERVAL_MS", POLL_INTERVAL_MS)?,
            heartbeat_interval_ms: env.parse_or("HEARTBEAT_INTERVAL_MS", HEARTBEAT_INTERVAL_MS)?,
            lease_duration_seconds: env
                .parse_or("LEASE_DURATION_SECONDS", LEASE_DURATION_SECONDS)?,
            scheduler_enabled: env.parse_or("SCHEDULER_ENABLED", SCHEDULER_ENABLED)?,
            scheduler_tick_ms: env.parse_or("SCHEDULER_TICK_MS", SCHEDULER_TICK_MS)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    const TEST_JWT_SECRET: &str = "test-only-jwt-secret-with-sufficient-length";
    const TEST_DB_PASSWORD: &str = "test-only-db-password";
    const TEST_METRICS_TOKEN: &str = "test-only-metrics-token";
    const TEST_AI_SERVICE_TOKEN: &str = "test-only-ai-service-token";

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |k| map.get(k).cloned()
    }

    #[test]
    fn missing_database_url_is_an_error() {
        let err = AppConfig::from_lookup(lookup(&[("JWT_SECRET", TEST_JWT_SECRET)])).unwrap_err();
        assert!(matches!(err, ConfigError::Missing("DATABASE_URL")));
    }

    #[test]
    fn missing_or_short_jwt_secret_is_an_error() {
        let err = AppConfig::from_lookup(lookup(&[("DATABASE_URL", "postgres://x")])).unwrap_err();
        assert!(matches!(err, ConfigError::Missing("JWT_SECRET")));
        let err = AppConfig::from_lookup(lookup(&[
            ("DATABASE_URL", "postgres://x"),
            ("JWT_SECRET", "short"),
        ]))
        .unwrap_err();
        assert!(matches!(err, ConfigError::TooShort("JWT_SECRET", _)));
    }

    #[test]
    fn defaults_apply_when_optional_values_absent() {
        let cfg = AppConfig::from_lookup(lookup(&[
            ("DATABASE_URL", "postgres://x"),
            ("JWT_SECRET", TEST_JWT_SECRET),
        ]))
        .unwrap();
        assert_eq!(cfg.port, app_config::PORT);
        assert!(cfg.run_migrations);
        assert!(cfg.cookie_secure);
        assert_eq!(cfg.password_algorithm, PasswordAlgorithm::ARGON2ID);
        assert_eq!(cfg.cors_allowed_origins, vec!["http://localhost:3000"]);
        assert!(cfg.worker_id.starts_with("agri-worker-"));
        assert!(cfg.ai_service_token.is_none());
    }

    #[test]
    fn invalid_values_are_reported() {
        let err = AppConfig::from_lookup(lookup(&[
            ("DATABASE_URL", "postgres://x"),
            ("JWT_SECRET", TEST_JWT_SECRET),
            ("PORT", "abc"),
        ]))
        .unwrap_err();
        assert!(matches!(err, ConfigError::Invalid { name: "PORT", .. }));
        let err = AppConfig::from_lookup(lookup(&[
            ("DATABASE_URL", "postgres://x"),
            ("JWT_SECRET", TEST_JWT_SECRET),
            ("PASSWORD_HASH_ALGORITHM", "md5"),
        ]))
        .unwrap_err();
        assert!(matches!(
            err,
            ConfigError::Invalid {
                name: "PASSWORD_HASH_ALGORITHM",
                ..
            }
        ));
    }

    #[test]
    fn cors_origins_are_split_and_trimmed() {
        let cfg = AppConfig::from_lookup(lookup(&[
            ("DATABASE_URL", "postgres://x"),
            ("JWT_SECRET", TEST_JWT_SECRET),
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

    #[test]
    fn wildcard_cors_origin_is_rejected() {
        let err = AppConfig::from_lookup(lookup(&[
            ("DATABASE_URL", "postgres://x"),
            ("JWT_SECRET", TEST_JWT_SECRET),
            ("CORS_ALLOWED_ORIGINS", "*"),
        ]))
        .unwrap_err();
        assert!(matches!(
            err,
            ConfigError::Invalid {
                name: "CORS_ALLOWED_ORIGINS",
                ..
            }
        ));
    }

    #[test]
    fn debug_redacts_all_secrets() {
        let db_url = format!("postgresql://postgres:{TEST_DB_PASSWORD}@db:5432/agri");
        let cfg = AppConfig::from_lookup(lookup(&[
            ("DATABASE_URL", &db_url),
            ("JWT_SECRET", TEST_JWT_SECRET),
            ("METRICS_TOKEN", TEST_METRICS_TOKEN),
            ("AI_SERVICE_TOKEN", TEST_AI_SERVICE_TOKEN),
        ]))
        .unwrap();
        let dbg = format!("{cfg:?}");
        assert!(!dbg.contains(TEST_DB_PASSWORD), "{dbg}");
        assert!(!dbg.contains(TEST_JWT_SECRET), "{dbg}");
        assert!(!dbg.contains(TEST_METRICS_TOKEN), "{dbg}");
        assert!(!dbg.contains(TEST_AI_SERVICE_TOKEN), "{dbg}");
        assert!(dbg.contains("[REDACTED]"), "{dbg}");
    }
}
