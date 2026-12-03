use diesel::prelude::*;

diesel::table! {
    soil_data (id) {
        id -> Int4,
        user_id -> Int4,
        b -> Float8,
        cu -> Float8,
        ec -> Float8,
        fe -> Float8,
        k -> Float8,
        mn -> Float8,
        n -> Float8,
        oc -> Float8,
        p -> Float8,
        s -> Float8,
        zn -> Float8,
        confidence -> Float8,
        fertility_class -> Text,
        ph -> Float8,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Int8,
        updated_by -> Nullable<Int4>,
        updated_at -> Int8,
        farm_id -> Nullable<Int4>,
    }
}

pub use self::soil_data::*;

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
