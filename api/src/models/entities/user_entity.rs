use diesel::prelude::*;

use crate::schema::{role, user, user_role};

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

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = role, check_for_backend(diesel::pg::Pg))]
pub struct RoleRow {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = user_role)]
pub struct NewUserRole {
    pub user_id: i32,
    pub role_id: i32,
    pub status: i32,
    pub created_by: Option<i32>,
}
