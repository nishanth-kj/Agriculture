use crate::config::ConfigError;
use crate::constants::PasswordAlgorithm;
use crate::utils::{EnvReader, SecretString};

/// 7 days (ADR-0002).
pub const JWT_TTL_SECONDS: i64 = 7 * 24 * 3600;
pub const MIN_JWT_SECRET_LENGTH: usize = 16;
pub const COOKIE_SECURE: bool = true;
pub const PASSWORD_HASH_ALGORITHM: PasswordAlgorithm = PasswordAlgorithm::Argon2id;
pub const LOGIN_RATE_PER_MINUTE: u32 = 10;
pub const AUTH_COOKIE_NAME: &str = "token";
pub const MIN_PASSWORD_LENGTH: usize = 8;
pub const MAX_PASSWORD_LENGTH: usize = 128;

/// `JWT_SECRET`. Required, at least [`MIN_JWT_SECRET_LENGTH`] characters; there is no
/// default secret.
pub fn resolve_jwt_secret(env: &EnvReader) -> Result<SecretString, ConfigError> {
    let secret = SecretString::new(env.required("JWT_SECRET")?);
    if secret.len() < MIN_JWT_SECRET_LENGTH {
        return Err(ConfigError::TooShort("JWT_SECRET", MIN_JWT_SECRET_LENGTH));
    }
    Ok(secret)
}

/// `JWT_TTL_SECONDS`, default [`JWT_TTL_SECONDS`].
pub fn resolve_jwt_ttl_seconds(env: &EnvReader) -> Result<i64, ConfigError> {
    env.parse_or("JWT_TTL_SECONDS", JWT_TTL_SECONDS)
}

/// `COOKIE_SECURE`, default [`COOKIE_SECURE`].
pub fn resolve_cookie_secure(env: &EnvReader) -> Result<bool, ConfigError> {
    env.parse_or("COOKIE_SECURE", COOKIE_SECURE)
}

/// `PASSWORD_HASH_ALGORITHM` (`argon2id` or `bcrypt`), default [`PASSWORD_HASH_ALGORITHM`].
pub fn resolve_password_algorithm(env: &EnvReader) -> Result<PasswordAlgorithm, ConfigError> {
    match env.optional("PASSWORD_HASH_ALGORITHM") {
        None => Ok(PASSWORD_HASH_ALGORITHM),
        Some(value) => PasswordAlgorithm::from_value(value.trim()).ok_or(ConfigError::Invalid {
            name: "PASSWORD_HASH_ALGORITHM",
            value,
        }),
    }
}

/// `LOGIN_RATE_PER_MINUTE`, default [`LOGIN_RATE_PER_MINUTE`].
pub fn resolve_login_rate_per_minute(env: &EnvReader) -> Result<u32, ConfigError> {
    env.parse_or("LOGIN_RATE_PER_MINUTE", LOGIN_RATE_PER_MINUTE)
}
