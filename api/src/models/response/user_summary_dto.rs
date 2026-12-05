use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct UserSummaryDto {
    pub id: i32,
    pub username: String,
    pub name: String,
    pub email: Option<String>,
}
