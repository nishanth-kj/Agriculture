//! W3C Trace Context (`traceparent`) for following one request across services (#44).
//!
//! An incoming `traceparent` is continued (same trace id, new span id); otherwise a new
//! trace starts. The value is returned on the response, written to the request log line,
//! and forwarded to the AI service, so logs from the web proxy, API and AI service can be
//! joined on `trace_id` without a tracing backend.

pub const TRACEPARENT_HEADER: &str = "traceparent";

tokio::task_local! {
    /// Trace of the HTTP request being handled (set by the request middleware).
    static CURRENT_TRACE: TraceContext;
}

/// Runs `fut` with `ctx` as the current trace.
pub async fn with_trace<F: std::future::Future>(ctx: TraceContext, fut: F) -> F::Output {
    CURRENT_TRACE.scope(ctx, fut).await
}

/// `traceparent` of the current request, if this code runs inside one.
pub fn current_traceparent() -> Option<String> {
    CURRENT_TRACE.try_with(TraceContext::header_value).ok()
}

/// A sampled W3C trace context: 32 hex trace id and 16 hex span (parent) id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceContext {
    pub trace_id: String,
    pub span_id: String,
}

impl TraceContext {
    /// Starts a new trace.
    pub fn new_root() -> Self {
        Self {
            trace_id: random_hex(32),
            span_id: random_hex(16),
        }
    }

    /// Continues the trace in `header`, or starts a new one if it is missing or invalid.
    pub fn continue_from(header: Option<&str>) -> Self {
        match header.and_then(parse_trace_id) {
            Some(trace_id) => Self {
                trace_id,
                span_id: random_hex(16),
            },
            None => Self::new_root(),
        }
    }

    /// `traceparent` header value for this span.
    pub fn header_value(&self) -> String {
        format!("00-{}-{}-01", self.trace_id, self.span_id)
    }
}

/// The trace id of a valid version-00 `traceparent`, lowercased.
fn parse_trace_id(value: &str) -> Option<String> {
    let parts: Vec<&str> = value.trim().split('-').collect();
    let [version, trace_id, span_id, flags] = parts.as_slice() else {
        return None;
    };
    let hex = |s: &str, len: usize| s.len() == len && s.chars().all(|c| c.is_ascii_hexdigit());
    let valid = *version == "00"
        && hex(trace_id, 32)
        && hex(span_id, 16)
        && hex(flags, 2)
        && !trace_id.chars().all(|c| c == '0')
        && !span_id.chars().all(|c| c == '0');
    valid.then(|| trace_id.to_ascii_lowercase())
}

fn random_hex(len: usize) -> String {
    let mut s = String::with_capacity(len);
    while s.len() < len {
        s.push_str(&uuid::Uuid::new_v4().simple().to_string());
    }
    s.truncate(len);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continues_a_valid_incoming_trace() {
        let incoming = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
        let ctx = TraceContext::continue_from(Some(incoming));
        assert_eq!(ctx.trace_id, "4bf92f3577b34da6a3ce929d0e0e4736");
        assert_ne!(ctx.span_id, "00f067aa0ba902b7");
        assert!(ctx
            .header_value()
            .starts_with("00-4bf92f3577b34da6a3ce929d0e0e4736-"));
    }

    #[test]
    fn starts_a_new_trace_for_missing_or_invalid_headers() {
        for bad in [
            None,
            Some("garbage"),
            Some("01-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01"),
            Some("00-00000000000000000000000000000000-00f067aa0ba902b7-01"),
            Some("00-4bf92f3577b34da6a3ce929d0e0e47-00f067aa0ba902b7-01"),
        ] {
            let ctx = TraceContext::continue_from(bad);
            assert_eq!(ctx.trace_id.len(), 32, "{bad:?}");
            assert_eq!(ctx.span_id.len(), 16, "{bad:?}");
            assert_eq!(
                parse_trace_id(&ctx.header_value()),
                Some(ctx.trace_id.clone())
            );
        }
    }
}
