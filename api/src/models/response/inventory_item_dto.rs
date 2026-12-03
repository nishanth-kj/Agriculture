use serde::Serialize;
use utoipa::ToSchema;

use crate::models::database::StockRow;
use crate::utils::validate::money_string;

// ---------- Inventory ----------

#[derive(Debug, Serialize, ToSchema)]
pub struct InventoryItemDto {
    pub id: i32,
    pub farm_id: Option<i32>,
    pub name: String,
    pub quantity: i32,
    pub location: String,
    /// Decimal string with 2 places, e.g. `"19.50"`.
    pub cost: String,
    pub selling_price: String,
    pub created_at: i64,
    pub updated_at: i64,
}

impl From<StockRow> for InventoryItemDto {
    fn from(r: StockRow) -> Self {
        Self {
            id: r.id,
            farm_id: r.farm_id,
            name: r.name,
            quantity: r.quantity,
            location: r.location,
            cost: money_string(&r.cost),
            selling_price: money_string(&r.selling_price),
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}
