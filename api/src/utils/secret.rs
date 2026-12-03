use std::fmt;

/// Opaque wrapper for secret strings (`JWT_SECRET`, `METRICS_TOKEN`, `AI_SERVICE_TOKEN`).
///
/// Prevents accidental logging via `Debug`/`Display` and requires calling [`expose`](Self::expose)
/// at the exact boundary where the secret is consumed.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretString(String);

impl SecretString {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Explicit opt-in access to the underlying secret material.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("\"[REDACTED]\"")
    }
}

impl fmt::Display for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_SECRET_VALUE: &str = "test-only-opaque-secret-value";

    #[test]
    fn debug_and_display_redact_secret_value() {
        let secret = SecretString::new(TEST_SECRET_VALUE);
        let dbg = format!("{secret:?}");
        let disp = format!("{secret}");
        assert!(!dbg.contains(TEST_SECRET_VALUE), "{dbg}");
        assert!(!disp.contains(TEST_SECRET_VALUE), "{disp}");
        assert!(dbg.contains("[REDACTED]"), "{dbg}");
        assert_eq!(disp, "[REDACTED]");
        assert_eq!(secret.expose(), TEST_SECRET_VALUE);
        assert_eq!(secret.len(), TEST_SECRET_VALUE.len());
        assert!(!secret.is_empty());
    }
}
