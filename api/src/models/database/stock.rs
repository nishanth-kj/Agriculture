use bigdecimal::BigDecimal;
use diesel::prelude::*;

diesel::table! {
    stock (id) {
        id -> Int4,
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

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = stock, check_for_backend(diesel::pg::Pg))]
pub struct StockRow {
    pub id: i32,
    pub name: String,
    pub quantity: i32,
    pub location: String,
    pub cost: BigDecimal,
    pub selling_price: BigDecimal,
    pub user_id: i32,
    pub status: i32,
    pub created_at: i64,
    pub updated_at: i64,
    pub farm_id: Option<i32>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = stock)]
pub struct NewStock<'a> {
    pub name: &'a str,
    pub quantity: i32,
    pub location: &'a str,
    pub cost: BigDecimal,
    pub selling_price: BigDecimal,
    pub user_id: i32,
    pub created_by: Option<i32>,
    pub farm_id: Option<i32>,
}

#[derive(Debug, Default, AsChangeset)]
#[diesel(table_name = stock)]
pub struct StockChanges {
    pub name: Option<String>,
    pub quantity: Option<i32>,
    pub location: Option<String>,
    pub cost: Option<BigDecimal>,
    pub selling_price: Option<BigDecimal>,
    pub updated_by: Option<i32>,
    pub updated_at: Option<i64>,
}
