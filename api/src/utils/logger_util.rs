use tracing::{debug, error, info, trace, warn};

pub struct LoggerUtil;

impl LoggerUtil {
    /// Standard info logging
    pub fn info(message: &str) {
        info!("{}", message);
    }

    /// Info logging with module or service context
    pub fn info_with_context(context: &str, message: &str) {
        info!("[{}] {}", context, message);
    }

    /// Standard warn logging
    pub fn warn(message: &str) {
        warn!("{}", message);
    }

    /// Warn logging with module or service context
    pub fn warn_with_context(context: &str, message: &str) {
        warn!("[{}] {}", context, message);
    }

    /// Standard error logging
    pub fn error(message: &str) {
        error!("{}", message);
    }

    /// Error logging with module or service context
    pub fn error_with_context(context: &str, message: &str) {
        error!("[{}] {}", context, message);
    }

    /// Standard debug logging
    pub fn debug(message: &str) {
        debug!("{}", message);
    }

    /// Debug logging with module or service context
    pub fn debug_with_context(context: &str, message: &str) {
        debug!("[{}] {}", context, message);
    }

    /// Standard trace logging
    pub fn trace(message: &str) {
        trace!("{}", message);
    }

    /// Trace logging with module or service context
    pub fn trace_with_context(context: &str, message: &str) {
        trace!("[{}] {}", context, message);
    }

    /// HTTP request/response latency logging: `[GET] /api/v1/farms -> 200 (3ms) rid=<id>`.
    /// Server errors log at `error`, client errors at `warn`, everything else at `info`.
    pub fn log_request(
        method: &str,
        path: &str,
        status: u16,
        duration_ms: u128,
        request_id: &str,
        trace_id: &str,
    ) {
        match status {
            500.. => error!(
                "[{}] {} -> {} ({}ms) rid={} trace={}",
                method, path, status, duration_ms, request_id, trace_id
            ),
            400..=499 => warn!(
                "[{}] {} -> {} ({}ms) rid={} trace={}",
                method, path, status, duration_ms, request_id, trace_id
            ),
            _ => info!(
                "[{}] {} -> {} ({}ms) rid={} trace={}",
                method, path, status, duration_ms, request_id, trace_id
            ),
        }
    }

    /// Authentication event logging
    pub fn log_auth(action: &str, identifier: &str, success: bool, ip: Option<&str>) {
        let ip_str = ip.unwrap_or("unknown_ip");
        if success {
            info!(
                "[AUTH:SUCCESS] Action='{}' Identifier='{}' IP='{}'",
                action, identifier, ip_str
            );
        } else {
            warn!(
                "[AUTH:FAILURE] Action='{}' Identifier='{}' IP='{}'",
                action, identifier, ip_str
            );
        }
    }

    /// Background job event logging: `[JOB:<event>] JobId='<id>' Type='<type>' - <details>`.
    pub fn log_job_event(job_id: &str, job_type: &str, event: &str, details: &str) {
        info!(
            "[JOB:{}] JobId='{}' Type='{}' - {}",
            event, job_id, job_type, details
        );
    }

    /// Database query execution logging
    pub fn log_db_query(query_name: &str, duration_ms: u128, success: bool) {
        if success {
            debug!(
                "[DB:QUERY] Query='{}' Duration={}ms Status=OK",
                query_name, duration_ms
            );
        } else {
            error!(
                "[DB:QUERY] Query='{}' Duration={}ms Status=FAILED",
                query_name, duration_ms
            );
        }
    }
}
