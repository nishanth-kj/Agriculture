use serde::Serialize;
use utoipa::ToSchema;

use crate::models::database::SoilRow;
use crate::models::request::SoilParameters;

#[derive(Debug, Serialize, ToSchema)]
pub struct SoilTestDto {
    pub id: i32,
    pub farm_id: Option<i32>,
    pub parameters: SoilParameters,
    pub fertility_class: String,
    pub confidence: f64,
    pub created_at: i64,
}

impl From<SoilRow> for SoilTestDto {
    fn from(r: SoilRow) -> Self {
        Self {
            id: r.id,
            farm_id: r.farm_id,
            parameters: SoilParameters {
                N: r.n,
                P: r.p,
                K: r.k,
                pH: r.ph,
                EC: r.ec,
                OC: r.oc,
                S: r.s,
                Zn: r.zn,
                Fe: r.fe,
                Cu: r.cu,
                Mn: r.mn,
                B: r.b,
            },
            fertility_class: r.fertility_class,
            confidence: r.confidence,
            created_at: r.created_at,
        }
    }
}
