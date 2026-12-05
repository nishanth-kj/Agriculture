use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;

use crate::constants::FarmRole;

#[derive(Debug, Serialize, ToSchema)]
pub struct MemberDto {
    pub user_id: i32,
    pub username: String,
    pub name: String,
    pub role: FarmRole,
    pub joined_at: DateTime<Utc>,
}
