use chrono::{DateTime, Utc};
use diesel::pg::PgConnection;
use diesel::prelude::*;

// ---------------------------------------------------------
// 1. Diesel Table Definition
// ---------------------------------------------------------
diesel::table! {
    farms (farms_id) {
        farms_id -> Int4,
        name -> Text,
        location -> Nullable<Text>,
        area_hectares -> Nullable<Float8>,
        owner_user_id -> Int4,
        status -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

pub use self::farms::*;

// ---------------------------------------------------------
// 2. Struct
// ---------------------------------------------------------
#[derive(Debug, Clone, Default, Queryable, Selectable, Identifiable, Insertable, AsChangeset)]
#[diesel(table_name = farms)]
#[diesel(primary_key(farms_id))]
#[diesel(treat_none_as_null = true)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Farm {
    #[diesel(skip_insertion)]
    pub farms_id: i32,
    pub name: String,
    pub location: Option<String>,
    pub area_hectares: Option<f64>,
    pub owner_user_id: i32,
    #[diesel(skip_insertion)]
    pub status: i32,
    #[diesel(skip_insertion)]
    pub created_at: DateTime<Utc>,
    #[diesel(skip_insertion)]
    pub updated_at: DateTime<Utc>,
}

// ---------------------------------------------------------
// 3. Impl Struct (Query Functions)
// ---------------------------------------------------------
impl Farm {
    pub fn find_by_id(conn: &mut PgConnection, id: i32) -> QueryResult<Self> {
        farms::table.find(id).select(Self::as_select()).first(conn)
    }

    /// The farm if it is active, else `None`.
    pub fn find_active(conn: &mut PgConnection, id: i32) -> QueryResult<Option<Self>> {
        farms::table
            .find(id)
            .filter(farms::status.eq(1))
            .select(Self::as_select())
            .first(conn)
            .optional()
    }

    pub fn create(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
        diesel::insert_into(farms::table)
            .values(row)
            .returning(Self::as_returning())
            .get_result(conn)
    }

    pub fn update(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
        diesel::update(farms::table.find(row.farms_id))
            .set(row)
            .returning(Self::as_returning())
            .get_result(conn)
    }
}
