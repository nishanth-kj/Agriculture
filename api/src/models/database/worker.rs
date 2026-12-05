use diesel::pg::PgConnection;
use diesel::prelude::*;

// ---------------------------------------------------------
// 1. Diesel Table Definition
// ---------------------------------------------------------
diesel::table! {
    worker (worker_id) {
        worker_id -> Int4,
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

// ---------------------------------------------------------
// 2. Struct
// ---------------------------------------------------------
#[derive(Debug, Clone, Default, Queryable, Selectable, Identifiable, Insertable, AsChangeset)]
#[diesel(table_name = worker)]
#[diesel(primary_key(worker_id))]
#[diesel(treat_none_as_null = true)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Worker {
    #[diesel(skip_insertion)]
    pub worker_id: i32,
    pub user_id: i32,
    pub farm: Option<String>,
    pub role: Option<String>,
    #[diesel(skip_insertion)]
    pub status: i32,
    pub created_by: Option<i32>,
    #[diesel(skip_insertion)]
    pub created_at: i64,
    pub updated_by: Option<i32>,
    #[diesel(skip_insertion)]
    pub updated_at: i64,
    pub farm_id: Option<i32>,
}

// ---------------------------------------------------------
// 3. Impl Struct (Query Functions)
// ---------------------------------------------------------
impl Worker {
    pub fn find_by_id(conn: &mut PgConnection, id: i32) -> QueryResult<Self> {
        worker::table.find(id).select(Self::as_select()).first(conn)
    }

    pub fn create(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
        diesel::insert_into(worker::table)
            .values(row)
            .returning(Self::as_returning())
            .get_result(conn)
    }

    pub fn update(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
        diesel::update(worker::table.find(row.worker_id))
            .set(row)
            .returning(Self::as_returning())
            .get_result(conn)
    }
}
