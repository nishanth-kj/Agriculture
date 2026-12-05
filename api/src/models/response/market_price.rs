use serde::Serialize;
use utoipa::ToSchema;

/// Latest mandi (wholesale market) price of a commodity, from data.gov.in.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MarketPriceDto {
    pub commodity: String,
    /// Modal price in ₹ per quintal (falls back to the minimum price).
    pub value: f64,
    pub state: String,
    pub market: String,
    pub variety: String,
    /// As published, e.g. `05/12/2026`.
    pub arrival_date: String,
}
