use bigdecimal::BigDecimal;
use serde::Deserialize;
use utoipa::ToSchema;

use crate::exceptions::AppException;
use crate::utils::validate;
use crate::utils::validate::{money, quantity};

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateInventoryRequest {
    pub name: String,
    pub quantity: i32,
    pub location: String,
    pub cost: f64,
    pub selling_price: f64,
}

impl CreateInventoryRequest {
    pub fn validate(self) -> Result<ValidInventory, AppException> {
        Ok(ValidInventory {
            name: validate::text("name", &self.name, 1, 120)?,
            quantity: quantity(self.quantity)?,
            location: validate::text("location", &self.location, 1, 200)?,
            cost: money("cost", self.cost)?,
            selling_price: money("selling_price", self.selling_price)?,
        })
    }
}

#[derive(Debug, Clone)]
pub struct ValidInventory {
    pub name: String,
    pub quantity: i32,
    pub location: String,
    pub cost: BigDecimal,
    pub selling_price: BigDecimal,
}
