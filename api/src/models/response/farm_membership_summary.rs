use serde::Serialize;
use utoipa::ToSchema;

use crate::constants::FarmRole;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FarmMembershipSummary {
    pub farm_id: i32,
    pub farm_name: String,
    pub role: FarmRole,
}
