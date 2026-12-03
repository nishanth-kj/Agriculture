use diesel::prelude::*;

diesel::table! {
    user (id) {
        id -> Int4,
        username -> Text,
        email -> Nullable<Text>,
        name -> Text,
        password -> Text,
        phone -> Nullable<Text>,
        avatar -> Nullable<Bytea>,
        parent_user_id -> Nullable<Int4>,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Int8,
        updated_by -> Nullable<Int4>,
        updated_at -> Int8,
        token_version -> Int4,
    }
}

pub use self::user::*;

/// Columns of `user` the API reads. `avatar` (bytea) is intentionally never loaded.
#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = user, check_for_backend(diesel::pg::Pg))]
pub struct UserRow {
    pub id: i32,
    pub username: String,
    pub email: Option<String>,
    pub name: String,
    pub password: String,
    pub phone: Option<String>,
    pub parent_user_id: Option<i32>,
    pub status: i32,
    pub token_version: i32,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = user)]
pub struct NewUser<'a> {
    pub username: &'a str,
    pub email: Option<&'a str>,
    pub name: &'a str,
    pub password: &'a str,
    pub parent_user_id: Option<i32>,
    pub status: i32,
    pub created_by: Option<i32>,
}
