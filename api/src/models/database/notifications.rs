use chrono::{DateTime, Utc};
use diesel::pg::PgConnection;
use diesel::prelude::*;
use uuid::Uuid;

// ---------------------------------------------------------
// 1. Diesel Table Definition
// ---------------------------------------------------------
diesel::table! {
    notifications (notifications_id) {
        notifications_id -> Int8,
        user_id -> Int4,
        farm_id -> Nullable<Int4>,
        title -> Text,
        body -> Text,
        job_id -> Nullable<Uuid>,
        read_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
    }
}

pub use self::notifications::*;

// ---------------------------------------------------------
// 2. Struct
// ---------------------------------------------------------
#[derive(Debug, Clone, Default, Queryable, Selectable, Identifiable, Insertable, AsChangeset)]
#[diesel(table_name = notifications)]
#[diesel(primary_key(notifications_id))]
#[diesel(treat_none_as_null = true)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Notification {
    #[diesel(skip_insertion)]
    pub notifications_id: i64,
    pub user_id: i32,
    pub farm_id: Option<i32>,
    pub title: String,
    pub body: String,
    pub job_id: Option<Uuid>,
    pub read_at: Option<DateTime<Utc>>,
    #[diesel(skip_insertion)]
    pub created_at: DateTime<Utc>,
}

// ---------------------------------------------------------
// 3. Impl Struct (Query Functions)
// ---------------------------------------------------------
impl Notification {
    pub fn find_by_id(conn: &mut PgConnection, id: i64) -> QueryResult<Self> {
        notifications::table
            .find(id)
            .select(Self::as_select())
            .first(conn)
    }

    pub fn create(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
        diesel::insert_into(notifications::table)
            .values(row)
            .returning(Self::as_returning())
            .get_result(conn)
    }
}
