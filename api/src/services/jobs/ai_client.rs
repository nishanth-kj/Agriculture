//! Client for the internal Django AI service (`/internal/v1/infer/*`, ADR-0004).

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use serde_json::{json, Value};

use crate::constants::SERVICE_TOKEN_HEADER;
use crate::utils::SecretString;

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

pub type AiFuture<'a> = Pin<Box<dyn Future<Output = Result<Value, AiError>> + Send + 'a>>;

/// Abstraction over the AI service so job logic can be tested without Django.
pub trait AiClient: Send + Sync {
    /// Calls `endpoint` with `input`; returns `{ "output": ..., "model": ... }`.
    fn infer<'a>(&'a self, endpoint: &'a str, input: &'a Value, deadline: Duration)
        -> AiFuture<'a>;
}

pub struct HttpAiClient {
    client: reqwest::Client,
    base_url: String,
    token: Option<SecretString>,
}

impl HttpAiClient {
    pub fn new(base_url: &str, token: Option<SecretString>) -> Self {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .build()
            .expect("reqwest client");
        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            token,
        }
    }
}

/// Maps an HTTP status to retryable/permanent.
pub fn classify_status(status: u16) -> Option<bool> {
    match status {
        200..=299 => None,
        408 | 425 | 429 => Some(true),
        400..=499 => Some(false),
        _ => Some(true),
    }
}

/// Extracts `{ output, model }` from the internal response envelope
/// `{ "result": {...}, "model": {...} }`.
pub fn normalize_response(body: Value) -> Result<Value, AiError> {
    match body {
        Value::Object(mut map) => {
            let output = map
                .remove("result")
                .ok_or_else(|| AiError::Retryable("AI response missing `result`".into()))?;
            let model = map.remove("model").unwrap_or(Value::Null);
            Ok(json!({ "output": output, "model": model }))
        }
        _ => Err(AiError::Retryable(
            "AI response is not a JSON object".into(),
        )),
    }
}

impl AiClient for HttpAiClient {
    fn infer<'a>(
        &'a self,
        endpoint: &'a str,
        input: &'a Value,
        deadline: Duration,
    ) -> AiFuture<'a> {
        Box::pin(async move {
            let url = format!("{}/internal/v1/infer/{endpoint}/", self.base_url);
            let mut req = self.client.post(&url).timeout(deadline).json(input);
            if let Some(t) = &self.token {
                req = req.header(SERVICE_TOKEN_HEADER, t.expose());
            }
            let resp = req.send().await.map_err(|e| {
                AiError::Retryable(format!("AI service unreachable: {}", e.without_url()))
            })?;
            let status = resp.status().as_u16();
            let body: Value = resp.json().await.unwrap_or(Value::Null);
            match classify_status(status) {
                None => normalize_response(body),
                Some(retry) => {
                    let detail = body
                        .get("detail")
                        .or_else(|| body.get("error"))
                        .and_then(Value::as_str)
                        .unwrap_or("no detail")
                        .chars()
                        .take(500)
                        .collect::<String>();
                    let msg = format!("AI service returned {status}: {detail}");
                    Err(if retry {
                        AiError::Retryable(msg)
                    } else {
                        AiError::Permanent(msg)
                    })
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_classification() {
        assert_eq!(classify_status(200), None);
        assert_eq!(classify_status(400), Some(false));
        assert_eq!(classify_status(422), Some(false));
        assert_eq!(classify_status(429), Some(true));
        assert_eq!(classify_status(503), Some(true));
    }

    #[test]
    fn response_envelope() {
        let v = normalize_response(json!({"result": {"a": 1}, "model": {"name": "m"}})).unwrap();
        assert_eq!(v["output"]["a"], 1);
        assert_eq!(v["model"]["name"], "m");
        assert!(normalize_response(json!({"x": 1})).is_err());
    }

    #[tokio::test]
    async fn sends_service_token_header_and_maps_403_to_permanent() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        let server = tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut buf = [0u8; 2048];
            let n = sock.read(&mut buf).await.unwrap();
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let body = r#"{"detail":"forbidden"}"#;
            let resp = format!(
                "HTTP/1.1 403 Forbidden\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            sock.write_all(resp.as_bytes()).await.unwrap();
            req
        });

        const TEST_SERVICE_TOKEN: &str = "test-only-service-token";

        let client = HttpAiClient::new(
            &format!("http://{addr}"),
            Some(SecretString::new(TEST_SERVICE_TOKEN)),
        );
        let err = client
            .infer("soil-fertility", &json!({"N": 1}), Duration::from_secs(2))
            .await
            .unwrap_err();
        assert!(
            matches!(err, AiError::Permanent(ref m) if m.contains("403")),
            "{err:?}"
        );

        let raw_req = server.await.unwrap();
        let expected_header = format!("x-service-token: {TEST_SERVICE_TOKEN}");
        assert!(
            raw_req.to_ascii_lowercase().contains(&expected_header),
            "missing X-Service-Token header in request:\n{raw_req}"
        );
    }
}
