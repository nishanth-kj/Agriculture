use diesel::pg::PgConnection;
use diesel::prelude::*;

// ---------------------------------------------------------
// 1. Diesel Table Definition
// ---------------------------------------------------------
diesel::table! {
    user (user_id) {
        user_id -> Int4,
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

// ---------------------------------------------------------
// 2. Struct
// ---------------------------------------------------------
/// Every column except `avatar` (bytea), which the API never loads.
#[derive(Debug, Clone, Default, Queryable, Selectable, Identifiable, Insertable, AsChangeset)]
#[diesel(table_name = user)]
#[diesel(primary_key(user_id))]
#[diesel(treat_none_as_null = true)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct User {
    #[diesel(skip_insertion)]
    pub user_id: i32,
    pub username: String,
    pub email: Option<String>,
    pub name: String,
    pub password: String,
    pub phone: Option<String>,
    pub parent_user_id: Option<i32>,
    pub status: i32,
    pub created_by: Option<i32>,
    #[diesel(skip_insertion)]
    pub created_at: i64,
    pub updated_by: Option<i32>,
    #[diesel(skip_insertion)]
    pub updated_at: i64,
    #[diesel(skip_insertion)]
    pub token_version: i32,
}

// ---------------------------------------------------------
// 3. Impl Struct (Query Functions)
// ---------------------------------------------------------
impl User {
    pub fn find_by_id(conn: &mut PgConnection, id: i32) -> QueryResult<Self> {
        user::table.find(id).select(Self::as_select()).first(conn)
    }

    /// Case-insensitive lookup by username or email.
    pub fn find_by_identifier(
        conn: &mut PgConnection,
        identifier: &str,
    ) -> QueryResult<Option<Self>> {
        user::table
            .filter(
                user::username
                    .ilike(identifier)
                    .or(user::email.ilike(identifier)),
            )
            .select(Self::as_select())
            .first(conn)
            .optional()
    }

    pub fn create(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
        diesel::insert_into(user::table)
            .values(row)
            .returning(Self::as_returning())
            .get_result(conn)
    }

    pub fn update(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
        diesel::update(user::table.find(row.user_id))
            .set(row)
            .returning(Self::as_returning())
            .get_result(conn)
    }
}
