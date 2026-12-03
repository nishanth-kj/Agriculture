use std::env;
use std::fmt;

use thiserror::Error;

use crate::constants::{
    DEFAULT_AI_REQUEST_TIMEOUT_MS, DEFAULT_AI_SERVICE_URL, DEFAULT_AI_SYNC_MAX_CONCURRENCY,
    DEFAULT_AI_SYNC_TIMEOUT_MS, DEFAULT_DB_POOL_SIZE, DEFAULT_JWT_TTL_SECONDS,
    DEFAULT_LOGIN_RATE_PER_MINUTE, DEFAULT_PORT, MIN_JWT_SECRET_LENGTH,
    QUEUE_DEFAULT_LEASE_SECONDS, QUEUE_POLL_INTERVAL_MS, SCHEDULER_TICK_MS,
};
use crate::utils::SecretString;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("required environment variable `{0}` is not set")]
    Missing(&'static str),
    #[error("environment variable `{name}` has an invalid value `{value}`")]
    Invalid { name: &'static str, value: String },
    #[error("environment variable `{0}` is too short (minimum {1} characters)")]
    TooShort(&'static str, usize),
}

/// Password hashing algorithm for new hashes (ADR-0002).
///
/// `bcrypt` keeps hashes readable by the legacy Next.js login while it is still serving
/// traffic; switch to `argon2id` once auth is fully on Rust. With `argon2id`, legacy bcrypt
/// hashes are upgraded transparently on the next successful login.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasswordAlgorithm {
    Argon2id,
    Bcrypt,
}

impl std::str::FromStr for PasswordAlgorithm {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "argon2id" | "argon2" => Ok(Self::Argon2id),
            "bcrypt" => Ok(Self::Bcrypt),
            _ => Err(()),
        }
    }
}

/// Process configuration, read once from the environment at startup.
///
/// Unlike Post-Board, there are no hard-coded fallback secrets: a missing required
/// value stops the process instead of silently running with an insecure default.
#[derive(Clone)]
pub struct AppConfig {
    pub port: u16,
    pub database_url: String,
    pub db_pool_size: u32,
    pub run_migrations: bool,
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
        Self::from_lookup(|key| env::var(key).ok())
    }

    /// Builds the config from any key lookup; used directly by tests.
    pub fn from_lookup<F>(get: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let non_empty = |key: &str| get(key).filter(|v| !v.trim().is_empty());

        let database_url = non_empty("DATABASE_URL").ok_or(ConfigError::Missing("DATABASE_URL"))?;

        let raw_jwt_secret = non_empty("JWT_SECRET").ok_or(ConfigError::Missing("JWT_SECRET"))?;
        let jwt_secret = SecretString::new(raw_jwt_secret);
        if jwt_secret.len() < MIN_JWT_SECRET_LENGTH {
            return Err(ConfigError::TooShort("JWT_SECRET", MIN_JWT_SECRET_LENGTH));
        }

        let cors_allowed_origins: Vec<String> = get("CORS_ALLOWED_ORIGINS")
            .unwrap_or_else(|| "http://localhost:3000".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if cors_allowed_origins.iter().any(|o| o == "*") {
            return Err(ConfigError::Invalid {
                name: "CORS_ALLOWED_ORIGINS",
                value: "*".to_string(),
            });
        }

        let worker_id = non_empty("WORKER_ID").unwrap_or_else(|| {
            format!(
                "agri-worker-{}",
                &uuid::Uuid::new_v4().simple().to_string()[..8]
            )
        });

        let password_algorithm = match non_empty("PASSWORD_HASH_ALGORITHM") {
            None => PasswordAlgorithm::Argon2id,
            Some(v) => v.parse().map_err(|_| ConfigError::Invalid {
                name: "PASSWORD_HASH_ALGORITHM",
                value: v,
            })?,
        };

        Ok(Self {
            port: parse(&get, "PORT", DEFAULT_PORT)?,
            database_url,
            db_pool_size: parse(&get, "DB_POOL_SIZE", DEFAULT_DB_POOL_SIZE)?,
            run_migrations: parse(&get, "RUN_MIGRATIONS", true)?,
            cors_allowed_origins,
            jwt_secret,
            jwt_ttl_seconds: parse(&get, "JWT_TTL_SECONDS", DEFAULT_JWT_TTL_SECONDS)?,
            cookie_secure: parse(&get, "COOKIE_SECURE", true)?,
            password_algorithm,
            login_rate_per_minute: parse(
                &get,
                "LOGIN_RATE_PER_MINUTE",
                DEFAULT_LOGIN_RATE_PER_MINUTE,
            )?,
            metrics_token: non_empty("METRICS_TOKEN").map(SecretString::new),
            ai_service_url: non_empty("AI_SERVICE_URL")
                .unwrap_or_else(|| DEFAULT_AI_SERVICE_URL.to_string())
                .trim_end_matches('/')
                .to_string(),
            ai_service_token: non_empty("AI_SERVICE_TOKEN").map(SecretString::new),
            ai_sync_max_concurrency: parse(
                &get,
                "AI_SYNC_MAX_CONCURRENCY",
                DEFAULT_AI_SYNC_MAX_CONCURRENCY,
            )?,
            ai_sync_timeout_ms: parse(&get, "AI_SYNC_TIMEOUT_MS", DEFAULT_AI_SYNC_TIMEOUT_MS)?,
            ai_request_timeout_ms: parse(
                &get,
                "AI_REQUEST_TIMEOUT_MS",
                DEFAULT_AI_REQUEST_TIMEOUT_MS,
            )?,
            worker_id,
            worker_concurrency: parse(&get, "WORKER_CONCURRENCY", 4)?,
            poll_interval_ms: parse(&get, "POLL_INTERVAL_MS", QUEUE_POLL_INTERVAL_MS)?,
            heartbeat_interval_ms: parse(&get, "HEARTBEAT_INTERVAL_MS", 10_000)?,
            lease_duration_seconds: parse(
                &get,
                "LEASE_DURATION_SECONDS",
                QUEUE_DEFAULT_LEASE_SECONDS,
            )?,
            scheduler_enabled: parse(&get, "SCHEDULER_ENABLED", true)?,
            scheduler_tick_ms: parse(&get, "SCHEDULER_TICK_MS", SCHEDULER_TICK_MS)?,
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
        assert_eq!(cfg.port, DEFAULT_PORT);
        assert!(cfg.run_migrations);
        assert!(cfg.cookie_secure);
        assert_eq!(cfg.password_algorithm, PasswordAlgorithm::Argon2id);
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
