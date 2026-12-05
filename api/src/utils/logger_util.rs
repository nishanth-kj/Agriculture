use tracing::{error, info, warn};

/// Plain logging at the three levels the API uses.
pub struct LoggerUtil;

impl LoggerUtil {
    pub fn info(message: &str) {
        info!("{message}");
    }

    pub fn warning(message: &str) {
        warn!("{message}");
    }

    pub fn error(message: &str) {
        error!("{message}");
    }
}
