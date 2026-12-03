#[derive(Debug, Clone, PartialEq)]
pub enum AiError {
    /// Network error, timeout, 5xx, 408 or 429 — worth retrying.
    Retryable(String),
    /// The service rejected the input (4xx) — retrying cannot help.
    Permanent(String),
}

impl std::fmt::Display for AiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AiError::Retryable(m) => write!(f, "retryable: {m}"),
            AiError::Permanent(m) => write!(f, "permanent: {m}"),
        }
    }
}
