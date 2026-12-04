use diesel::pg::PgConnection;
use diesel::prelude::*;

// ---------------------------------------------------------
// 1. Diesel Table Definition
// ---------------------------------------------------------
diesel::table! {
    crop_prediction (crop_prediction_id) {
        crop_prediction_id -> Int4,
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

// ---------------------------------------------------------
// 2. Struct
// ---------------------------------------------------------
#[derive(Debug, Clone, Default, Queryable, Selectable, Identifiable, Insertable, AsChangeset)]
#[diesel(table_name = crop_prediction)]
#[diesel(primary_key(crop_prediction_id))]
#[diesel(treat_none_as_null = true)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct CropPrediction {
    #[diesel(skip_insertion)]
    pub crop_prediction_id: i32,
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
    #[diesel(skip_insertion)]
    pub created_at: i64,
    pub farm_id: Option<i32>,
}

// ---------------------------------------------------------
// 3. Impl Struct (Query Functions)
// ---------------------------------------------------------
impl CropPrediction {
    pub fn find_by_id(conn: &mut PgConnection, id: i32) -> QueryResult<Self> {
        crop_prediction::table
            .find(id)
            .select(Self::as_select())
            .first(conn)
    }

    pub fn create(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
        diesel::insert_into(crop_prediction::table)
            .values(row)
            .returning(Self::as_returning())
            .get_result(conn)
    }
}
