use serde::Serialize;
use utoipa::ToSchema;

use crate::models::response::CountByLabel;

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminDashboardDto {
    pub total_users: i64,
    pub total_farms: i64,
    /// Sum of `selling_price * quantity` over all inventory, decimal string.
    pub total_inventory_value: String,
    pub role_distribution: Vec<CountByLabel>,
    pub jobs_by_status: Vec<CountByLabel>,
}
