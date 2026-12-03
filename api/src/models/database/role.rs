use diesel::prelude::*;

diesel::table! {
    role (id) {
        id -> Int4,
        name -> Text,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Int8,
        updated_by -> Nullable<Int4>,
        updated_at -> Int8,
    }
}

pub use self::role::*;

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = role, check_for_backend(diesel::pg::Pg))]
pub struct RoleRow {
    pub id: i32,
    pub name: String,
}
