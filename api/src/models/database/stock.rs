use bigdecimal::BigDecimal;
use diesel::pg::PgConnection;
use diesel::prelude::*;

// ---------------------------------------------------------
// 1. Diesel Table Definition
// ---------------------------------------------------------
diesel::table! {
    stock (stock_id) {
        stock_id -> Int4,
        name -> Text,
        quantity -> Int4,
        location -> Text,
        cost -> Numeric,
        selling_price -> Numeric,
        user_id -> Int4,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Int8,
        updated_by -> Nullable<Int4>,
        updated_at -> Int8,
        farm_id -> Nullable<Int4>,
    }
}

pub use self::stock::*;

// ---------------------------------------------------------
// 2. Struct
// ---------------------------------------------------------
#[derive(Debug, Clone, Default, Queryable, Selectable, Identifiable, Insertable, AsChangeset)]
#[diesel(table_name = stock)]
#[diesel(primary_key(stock_id))]
#[diesel(treat_none_as_null = true)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Stock {
    #[diesel(skip_insertion)]
    pub stock_id: i32,
    pub name: String,
    pub quantity: i32,
    pub location: String,
    pub cost: BigDecimal,
    pub selling_price: BigDecimal,
    pub user_id: i32,
    #[diesel(skip_insertion)]
    pub status: i32,
    pub created_by: Option<i32>,
    #[diesel(skip_insertion)]
    pub created_at: i64,
    pub updated_by: Option<i32>,
    #[diesel(skip_insertion)]
    pub updated_at: i64,
    pub farm_id: Option<i32>,
}

// ---------------------------------------------------------
// 3. Impl Struct (Query Functions)
// ---------------------------------------------------------
impl Stock {
    pub fn find_by_id(conn: &mut PgConnection, id: i32) -> QueryResult<Self> {
        stock::table.find(id).select(Self::as_select()).first(conn)
    }

    /// An active item on `farm_id`, or `None`.
    pub fn find_on_farm(conn: &mut PgConnection, id: i32, f_id: i32) -> QueryResult<Option<Self>> {
        stock::table
            .find(id)
            .filter(stock::farm_id.eq(f_id))
            .filter(stock::status.eq(1))
            .select(Self::as_select())
            .first(conn)
            .optional()
    }

    pub fn create(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
        diesel::insert_into(stock::table)
            .values(row)
            .returning(Self::as_returning())
            .get_result(conn)
    }

    pub fn update(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
        diesel::update(stock::table.find(row.stock_id))
            .set(row)
            .returning(Self::as_returning())
            .get_result(conn)
    }
}
