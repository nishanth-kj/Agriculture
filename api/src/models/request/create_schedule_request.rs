use serde::Deserialize;
use serde_json::Value;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateScheduleRequest {
    pub name: String,
    pub job_type: String,
    #[schema(value_type = Object)]
    pub input: Value,
    pub cron_expression: String,
    pub enabled: Option<bool>,
}
