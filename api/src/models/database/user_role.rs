use diesel::pg::PgConnection;
use diesel::prelude::*;

// ---------------------------------------------------------
// 1. Diesel Table Definition
// ---------------------------------------------------------
diesel::table! {
    /// `role_id` is a `GlobalRole` code (1 = ADMIN, 2 = FARMER, 3 = WORKER).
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

// ---------------------------------------------------------
// 2. Struct
// ---------------------------------------------------------
#[derive(Debug, Clone, Default, Queryable, Selectable, Identifiable, Insertable, AsChangeset)]
#[diesel(table_name = user_role)]
#[diesel(primary_key(user_id, role_id))]
#[diesel(treat_none_as_null = true)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct UserRole {
    pub user_id: i32,
    pub role_id: i32,
    pub status: i32,
    pub created_by: Option<i32>,
    #[diesel(skip_insertion)]
    pub created_at: i64,
    pub updated_by: Option<i32>,
    #[diesel(skip_insertion)]
    pub updated_at: i64,
}

// ---------------------------------------------------------
// 3. Impl Struct (Query Functions)
// ---------------------------------------------------------
impl UserRole {
    pub fn find_by_id(conn: &mut PgConnection, u_id: i32, r_id: i32) -> QueryResult<Self> {
        user_role::table
            .find((u_id, r_id))
            .select(Self::as_select())
            .first(conn)
    }

    pub fn list_by_user(conn: &mut PgConnection, u_id: i32) -> QueryResult<Vec<Self>> {
        user_role::table
            .filter(user_role::user_id.eq(u_id))
            .select(Self::as_select())
            .load(conn)
    }

    /// Inserts the role; an existing (user, role) pair is left as it is.
    pub fn create(conn: &mut PgConnection, row: &Self) -> QueryResult<usize> {
        diesel::insert_into(user_role::table)
            .values(row)
            .on_conflict_do_nothing()
            .execute(conn)
    }
}
