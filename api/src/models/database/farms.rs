use chrono::{DateTime, Utc};
use diesel::prelude::*;

diesel::table! {
    farms (id) {
        id -> Int4,
        name -> Text,
        location -> Nullable<Text>,
        area_hectares -> Nullable<Float8>,
        owner_user_id -> Int4,
        status -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

pub use self::farms::*;

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = farms, check_for_backend(diesel::pg::Pg))]
pub struct FarmRow {
    pub id: i32,
    pub name: String,
    pub location: Option<String>,
    pub area_hectares: Option<f64>,
    pub owner_user_id: i32,
    pub status: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = farms)]
pub struct NewFarm<'a> {
    pub name: &'a str,
    pub location: Option<&'a str>,
    pub area_hectares: Option<f64>,
    pub owner_user_id: i32,
}
