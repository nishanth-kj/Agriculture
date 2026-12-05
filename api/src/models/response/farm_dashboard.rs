use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct FarmDashboardDto {
    pub farm_id: i32,
    pub inventory_items: i64,
    pub inventory_units: i64,
    /// Sum of `selling_price * quantity`, as a decimal string.
    pub inventory_revenue: String,
    /// Sum of `cost * quantity`, as a decimal string.
    pub inventory_cost: String,
    pub inventory_profit: String,
    pub members: i64,
    pub latest_soil_fertility: Option<String>,
    pub pending_jobs: i64,
}
