use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct CountByLabel {
    pub label: String,
    pub count: i64,
}
