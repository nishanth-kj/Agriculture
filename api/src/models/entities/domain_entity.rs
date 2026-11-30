use bigdecimal::BigDecimal;
use diesel::prelude::*;

use crate::schema::{crop_prediction, soil_data, stock, worker};

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = stock, check_for_backend(diesel::pg::Pg))]
pub struct StockRow {
    pub id: i32,
    pub name: String,
    pub quantity: i32,
    pub location: String,
    pub cost: BigDecimal,
    pub selling_price: BigDecimal,
    pub user_id: i32,
    pub status: i32,
    pub created_at: i64,
    pub updated_at: i64,
    pub farm_id: Option<i32>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = stock)]
pub struct NewStock<'a> {
    pub name: &'a str,
    pub quantity: i32,
    pub location: &'a str,
    pub cost: BigDecimal,
    pub selling_price: BigDecimal,
    pub user_id: i32,
    pub created_by: Option<i32>,
    pub farm_id: Option<i32>,
}

#[derive(Debug, Default, AsChangeset)]
#[diesel(table_name = stock)]
pub struct StockChanges {
    pub name: Option<String>,
    pub quantity: Option<i32>,
    pub location: Option<String>,
    pub cost: Option<BigDecimal>,
    pub selling_price: Option<BigDecimal>,
    pub updated_by: Option<i32>,
    pub updated_at: Option<i64>,
}

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = soil_data, check_for_backend(diesel::pg::Pg))]
pub struct SoilRow {
    pub id: i32,
    pub user_id: i32,
    pub n: f64,
    pub p: f64,
    pub k: f64,
    pub ph: f64,
    pub ec: f64,
    pub oc: f64,
    pub s: f64,
    pub zn: f64,
    pub fe: f64,
    pub cu: f64,
    pub mn: f64,
    pub b: f64,
    pub fertility_class: String,
    pub confidence: f64,
    pub status: i32,
    pub created_at: i64,
    pub farm_id: Option<i32>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = soil_data)]
pub struct NewSoil {
    pub user_id: i32,
    pub n: f64,
    pub p: f64,
    pub k: f64,
    pub ph: f64,
    pub ec: f64,
    pub oc: f64,
    pub s: f64,
    pub zn: f64,
    pub fe: f64,
    pub cu: f64,
    pub mn: f64,
    pub b: f64,
    pub fertility_class: String,
    pub confidence: f64,
    pub created_by: Option<i32>,
    pub farm_id: Option<i32>,
}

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

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = worker, check_for_backend(diesel::pg::Pg))]
pub struct WorkerRow {
    pub id: i32,
    pub user_id: i32,
    pub farm: Option<String>,
    pub role: Option<String>,
    pub status: i32,
    pub created_at: i64,
    pub farm_id: Option<i32>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = worker)]
pub struct NewWorker<'a> {
    pub user_id: i32,
    pub farm: Option<&'a str>,
    pub role: Option<&'a str>,
    pub created_by: Option<i32>,
    pub farm_id: Option<i32>,
}
