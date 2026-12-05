use serde::Serialize;
use utoipa::ToSchema;

use crate::models::response::UserSummaryDto;

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminWorkerDto {
    pub id: i32,
    pub farm: Option<String>,
    pub role: Option<String>,
    pub farm_id: Option<i32>,
    pub status: i32,
    pub created_at: i64,
    pub user: UserSummaryDto,
}
