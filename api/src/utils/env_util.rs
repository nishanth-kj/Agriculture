//! One place that reads configuration values from the environment.
//!
//! Every `config::*::resolve_*` function goes through [`EnvReader`], so empty values and
//! parse errors are handled the same way for every variable.

use std::str::FromStr;

use crate::config::ConfigError;

type Lookup = Box<dyn Fn(&str) -> Option<String>>;

/// Reads values by key from the process environment or, in tests, from any lookup.
/// Empty or whitespace-only values count as unset.
pub struct EnvReader {
    get: Lookup,
}

impl EnvReader {
    /// Reads from the process environment.
    pub fn process() -> Self {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    pub fn from_lookup<F>(get: F) -> Self
    where
        F: Fn(&str) -> Option<String> + 'static,
    {
        Self { get: Box::new(get) }
    }

    /// The value, or `None` when unset or empty.
    pub fn optional(&self, key: &str) -> Option<String> {
        (self.get)(key).filter(|v| !v.trim().is_empty())
    }

    /// The value, or [`ConfigError::Missing`] when unset or empty.
    pub fn required(&self, key: &'static str) -> Result<String, ConfigError> {
        self.optional(key).ok_or(ConfigError::Missing(key))
    }

    /// The value, or `default` when unset or empty.
    pub fn string_or(&self, key: &str, default: &str) -> String {
        self.optional(key).unwrap_or_else(|| default.to_string())
    }

    /// The parsed value, or `default` when unset or empty.
    pub fn parse_or<T: FromStr>(&self, key: &'static str, default: T) -> Result<T, ConfigError> {
        match self.optional(key) {
            None => Ok(default),
            Some(value) => value
                .trim()
                .parse()
                .map_err(|_| ConfigError::Invalid { name: key, value }),
        }
    }

    /// A comma-separated list (trimmed, empty items dropped), or `default` when unset.
    pub fn list_or(&self, key: &str, default: &str) -> Vec<String> {
        self.string_or(key, default)
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }
}
