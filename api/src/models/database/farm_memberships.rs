use chrono::{DateTime, Utc};
use diesel::prelude::*;

diesel::table! {
    farm_memberships (farm_id, user_id) {
        farm_id -> Int4,
        user_id -> Int4,
        role -> Text,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Timestamptz,
    }
}

pub use self::farm_memberships::*;

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = farm_memberships, check_for_backend(diesel::pg::Pg))]
pub struct MembershipRow {
    pub farm_id: i32,
    pub user_id: i32,
    pub role: String,
    pub status: i32,
    pub created_by: Option<i32>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = farm_memberships)]
pub struct NewMembership<'a> {
    pub farm_id: i32,
    pub user_id: i32,
    pub role: &'a str,
    pub created_by: Option<i32>,
}
