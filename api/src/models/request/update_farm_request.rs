use serde::Deserialize;
use utoipa::ToSchema;

use crate::exceptions::AppException;
use crate::utils::validate;

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateFarmRequest {
    pub name: Option<String>,
    pub location: Option<String>,
    pub area_hectares: Option<f64>,
}

impl UpdateFarmRequest {
    pub fn validate(self) -> Result<ValidFarmUpdate, AppException> {
        Ok(ValidFarmUpdate {
            name: self
                .name
                .as_deref()
                .map(|n| validate::text("name", n, 1, 120))
                .transpose()?,
            location: validate::optional_text("location", self.location.as_deref(), 200)?,
            area_hectares: self
                .area_hectares
                .map(|a| validate::number("area_hectares", a, 0.0001, 1_000_000.0))
                .transpose()?,
        })
    }
}

#[derive(Debug, Default)]
pub struct ValidFarmUpdate {
    pub name: Option<String>,
    pub location: Option<String>,
    pub area_hectares: Option<f64>,
}
