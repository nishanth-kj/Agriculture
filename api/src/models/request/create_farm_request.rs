use serde::Deserialize;
use utoipa::ToSchema;

use crate::exceptions::AppException;
use crate::utils::validate;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateFarmRequest {
    pub name: String,
    pub location: Option<String>,
    pub area_hectares: Option<f64>,
}

impl CreateFarmRequest {
    pub fn validate(self) -> Result<ValidFarm, AppException> {
        Ok(ValidFarm {
            name: validate::text("name", &self.name, 1, 120)?,
            location: validate::optional_text("location", self.location.as_deref(), 200)?,
            area_hectares: self
                .area_hectares
                .map(|a| validate::number("area_hectares", a, 0.0001, 1_000_000.0))
                .transpose()?,
        })
    }
}

#[derive(Debug, Clone)]
pub struct ValidFarm {
    pub name: String,
    pub location: Option<String>,
    pub area_hectares: Option<f64>,
}
