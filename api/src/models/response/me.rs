use serde::Serialize;
use utoipa::ToSchema;

use crate::models::response::FarmMembershipSummary;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MeDto {
    pub id: i32,
    pub username: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    /// Global role: `ADMIN`, `FARMER` or `WORKER`.
    /// `GlobalRole` code.
    pub role: i32,
    pub farms: Vec<FarmMembershipSummary>,
}
