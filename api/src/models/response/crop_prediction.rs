use serde::Serialize;
use utoipa::ToSchema;

use crate::models::database::CropPrediction;

// ---------- Crop predictions ----------

#[derive(Debug, Serialize, ToSchema)]
pub struct CropPredictionDto {
    pub id: i32,
    pub farm_id: Option<i32>,
    pub soil_test_id: Option<i32>,
    pub crop: String,
    pub state: String,
    pub season: String,
    pub area_hectares: f64,
    pub custom_question: Option<String>,
    pub prediction: Option<String>,
    pub yield_per_hectare: Option<String>,
    pub total_yield: Option<String>,
    pub profitability: Option<String>,
    pub techniques: Option<String>,
    pub created_at: i64,
}

impl From<CropPrediction> for CropPredictionDto {
    fn from(r: CropPrediction) -> Self {
        Self {
            id: r.crop_prediction_id,
            farm_id: r.farm_id,
            soil_test_id: r.soil_data_id,
            crop: r.crop,
            state: r.state,
            season: r.season,
            area_hectares: r.area_hectares,
            custom_question: r.custom_question,
            prediction: r.prediction,
            yield_per_hectare: r.yield_per_hectare,
            total_yield: r.total_yield,
            profitability: r.profitability,
            techniques: r.techniques,
            created_at: r.created_at,
        }
    }
}
