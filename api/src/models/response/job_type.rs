use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct JobTypeDto {
    pub job_type: &'static str,
    pub description: &'static str,
    pub sync_allowed: bool,
    pub schedulable: bool,
    pub max_attempts: i32,
}
