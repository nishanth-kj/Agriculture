use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;

use crate::constants::FarmRole;
use crate::models::database::FarmRow;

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
