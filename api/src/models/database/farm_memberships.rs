use chrono::{DateTime, Utc};
use diesel::pg::PgConnection;
use diesel::prelude::*;

// ---------------------------------------------------------
// 1. Diesel Table Definition
// ---------------------------------------------------------
diesel::table! {
    farm_memberships (farm_id, user_id) {
        farm_id -> Int4,
        user_id -> Int4,
        farm_role -> Int4,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Timestamptz,
    }
}

pub use self::farm_memberships::*;

// ---------------------------------------------------------
// 2. Struct
// ---------------------------------------------------------
#[derive(Debug, Clone, Default, Queryable, Selectable, Identifiable, Insertable, AsChangeset)]
#[diesel(table_name = farm_memberships)]
#[diesel(primary_key(farm_id, user_id))]
#[diesel(treat_none_as_null = true)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct FarmMembership {
    pub farm_id: i32,
    pub user_id: i32,
    /// `FarmRole` code.
    pub farm_role: i32,
    #[diesel(skip_insertion)]
    pub status: i32,
    pub created_by: Option<i32>,
    #[diesel(skip_insertion)]
    pub created_at: DateTime<Utc>,
}

// ---------------------------------------------------------
// 3. Impl Struct (Query Functions)
// ---------------------------------------------------------
impl FarmMembership {
    pub fn find_by_id(conn: &mut PgConnection, f_id: i32, u_id: i32) -> QueryResult<Self> {
        farm_memberships::table
            .find((f_id, u_id))
            .select(Self::as_select())
            .first(conn)
    }

    /// The active membership of `user_id` on `farm_id`, or `None`.
    pub fn find_active(conn: &mut PgConnection, f_id: i32, u_id: i32) -> QueryResult<Option<Self>> {
        farm_memberships::table
            .find((f_id, u_id))
            .filter(farm_memberships::status.eq(1))
            .select(Self::as_select())
            .first(conn)
            .optional()
    }

    pub fn list_by_farm(conn: &mut PgConnection, f_id: i32) -> QueryResult<Vec<Self>> {
        farm_memberships::table
            .filter(farm_memberships::farm_id.eq(f_id))
            .filter(farm_memberships::status.eq(1))
            .select(Self::as_select())
            .load(conn)
    }

    pub fn create(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
        diesel::insert_into(farm_memberships::table)
            .values(row)
            .returning(Self::as_returning())
            .get_result(conn)
    }
}
