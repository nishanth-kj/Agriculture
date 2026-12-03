use diesel::prelude::*;

diesel::table! {
    worker (id) {
        id -> Int4,
        user_id -> Int4,
        farm -> Nullable<Text>,
        role -> Nullable<Text>,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Int8,
        updated_by -> Nullable<Int4>,
        updated_at -> Int8,
        farm_id -> Nullable<Int4>,
    }
}

pub use self::worker::*;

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
