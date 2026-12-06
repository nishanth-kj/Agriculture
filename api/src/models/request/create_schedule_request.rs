use crate::constants::JobType;
use serde::Deserialize;
use serde_json::Value;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateScheduleRequest {
    pub name: String,
    /// `JobType` code (or its value).
    pub job_type: JobType,
    #[schema(value_type = Object)]
    pub input: Value,
    pub cron_expression: String,
    pub enabled: Option<bool>,
}
