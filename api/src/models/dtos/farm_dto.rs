use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::constants::FarmRole;
use crate::models::entities::FarmRow;
use crate::utils::{validate, AppError};

#[derive(Debug, Serialize, ToSchema)]
pub struct FarmDto {
    pub id: i32,
    pub name: String,
    pub location: Option<String>,
    pub area_hectares: Option<f64>,
    pub owner_user_id: i32,
    /// The caller's role on this farm (`null` for platform admins who are not members).
    pub my_role: Option<FarmRole>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl FarmDto {
    pub fn from_row(r: FarmRow, my_role: Option<FarmRole>) -> Self {
        Self {
            id: r.id,
            name: r.name,
            location: r.location,
            area_hectares: r.area_hectares,
            owner_user_id: r.owner_user_id,
            my_role,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateFarmRequest {
    pub name: String,
    pub location: Option<String>,
    pub area_hectares: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct ValidFarm {
    pub name: String,
    pub location: Option<String>,
    pub area_hectares: Option<f64>,
}

impl CreateFarmRequest {
    pub fn validate(self) -> Result<ValidFarm, AppError> {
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

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateFarmRequest {
    pub name: Option<String>,
    pub location: Option<String>,
    pub area_hectares: Option<f64>,
}

#[derive(Debug, Default)]
pub struct ValidFarmUpdate {
    pub name: Option<String>,
    pub location: Option<String>,
    pub area_hectares: Option<f64>,
}

impl UpdateFarmRequest {
    pub fn validate(self) -> Result<ValidFarmUpdate, AppError> {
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

#[derive(Debug, Serialize, ToSchema)]
pub struct MemberDto {
    pub user_id: i32,
    pub username: String,
    pub name: String,
    pub role: FarmRole,
    pub joined_at: DateTime<Utc>,
}

/// Adds an existing account (by username or email) to the farm.
#[derive(Debug, Deserialize, ToSchema)]
pub struct AddMemberRequest {
    pub identifier: String,
    pub role: FarmRole,
}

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
