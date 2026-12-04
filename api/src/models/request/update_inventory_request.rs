use bigdecimal::BigDecimal;
use serde::Deserialize;
use utoipa::ToSchema;

use crate::exceptions::AppException;
use crate::utils::validate;
use crate::utils::validate::{money, quantity};

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateInventoryRequest {
    pub name: Option<String>,
    pub quantity: Option<i32>,
    pub location: Option<String>,
    pub cost: Option<f64>,
    pub selling_price: Option<f64>,
}

impl UpdateInventoryRequest {
    pub fn validate(self) -> Result<ValidInventoryUpdate, AppException> {
        let v = ValidInventoryUpdate {
            name: self
                .name
                .as_deref()
                .map(|n| validate::text("name", n, 1, 120))
                .transpose()?,
            quantity: self.quantity.map(quantity).transpose()?,
            location: self
                .location
                .as_deref()
                .map(|n| validate::text("location", n, 1, 200))
                .transpose()?,
            cost: self.cost.map(|c| money("cost", c)).transpose()?,
            selling_price: self
                .selling_price
                .map(|c| money("selling_price", c))
                .transpose()?,
        };
        if v.name.is_none()
            && v.quantity.is_none()
            && v.location.is_none()
            && v.cost.is_none()
            && v.selling_price.is_none()
        {
            return Err(AppException::BadRequest("no fields to update".into()));
        }
        Ok(v)
    }
}

#[derive(Debug, Default)]
pub struct ValidInventoryUpdate {
    pub name: Option<String>,
    pub quantity: Option<i32>,
    pub location: Option<String>,
    pub cost: Option<BigDecimal>,
    pub selling_price: Option<BigDecimal>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_update_requires_a_field() {
        let empty = UpdateInventoryRequest {
            name: None,
            quantity: None,
            location: None,
            cost: None,
            selling_price: None,
        };
        assert!(empty.validate().is_err());
    }
}
