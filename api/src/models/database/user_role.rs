use diesel::prelude::*;

diesel::table! {
    user_role (user_id, role_id) {
        user_id -> Int4,
        role_id -> Int4,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Int8,
        updated_by -> Nullable<Int4>,
        updated_at -> Int8,
    }
}

pub use self::user_role::*;

#[derive(Debug, Insertable)]
#[diesel(table_name = user_role)]
pub struct NewUserRole {
    pub user_id: i32,
    pub role_id: i32,
    pub status: i32,
    pub created_by: Option<i32>,
}
