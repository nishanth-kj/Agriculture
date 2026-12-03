use diesel::prelude::*;

diesel::table! {
    crop_prediction (id) {
        id -> Int4,
        user_id -> Int4,
        soil_data_id -> Nullable<Int4>,
        crop -> Text,
        state -> Text,
        season -> Text,
        area_hectares -> Float8,
        custom_question -> Nullable<Text>,
        prediction -> Nullable<Text>,
        yield_per_hectare -> Nullable<Text>,
        total_yield -> Nullable<Text>,
        profitability -> Nullable<Text>,
        techniques -> Nullable<Text>,
        raw_ai_response -> Nullable<Text>,
        created_at -> Int8,
        farm_id -> Nullable<Int4>,
    }
}

pub use self::crop_prediction::*;

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = crop_prediction, check_for_backend(diesel::pg::Pg))]
pub struct CropPredictionRow {
    pub id: i32,
    pub user_id: i32,
    pub soil_data_id: Option<i32>,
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
    pub farm_id: Option<i32>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = crop_prediction)]
pub struct NewCropPrediction {
    pub user_id: i32,
    pub soil_data_id: Option<i32>,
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
    pub raw_ai_response: Option<String>,
    pub farm_id: Option<i32>,
}
