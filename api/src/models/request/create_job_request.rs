use serde::Deserialize;
use serde_json::Value;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateJobRequest {
    /// One of the types listed by `GET /api/v1/jobs/types`.
    pub job_type: String,
    pub farm_id: i32,
    #[schema(value_type = Object)]
    pub input: Value,
}
