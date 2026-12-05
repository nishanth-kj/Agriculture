use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct LivenessDto {
    /// Always `ok` while the process is serving requests.
    pub status: &'static str,
    pub version: &'static str,
    pub uptime_seconds: u64,
}
