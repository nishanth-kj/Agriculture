use chrono::{DateTime, Utc};
use diesel::prelude::*;

diesel::table! {
    notifications (id) {
        id -> Int8,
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

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = notifications, check_for_backend(diesel::pg::Pg))]
pub struct NotificationRow {
    pub id: i64,
    pub user_id: i32,
    pub farm_id: Option<i32>,
    pub title: String,
    pub body: String,
    pub job_id: Option<uuid::Uuid>,
    pub read_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = notifications)]
pub struct NewNotification {
    pub user_id: i32,
    pub farm_id: Option<i32>,
    pub title: String,
    pub body: String,
    pub job_id: Option<uuid::Uuid>,
}
