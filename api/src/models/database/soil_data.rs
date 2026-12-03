use diesel::pg::PgConnection;
use diesel::prelude::*;

// ---------------------------------------------------------
// 1. Diesel Table Definition
// ---------------------------------------------------------
diesel::table! {
    soil_data (soil_data_id) {
        soil_data_id -> Int4,
        user_id -> Int4,
        b -> Float8,
        cu -> Float8,
        ec -> Float8,
        fe -> Float8,
        k -> Float8,
        mn -> Float8,
        n -> Float8,
        oc -> Float8,
        p -> Float8,
        s -> Float8,
        zn -> Float8,
        confidence -> Float8,
        fertility_class -> Text,
        ph -> Float8,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Int8,
        updated_by -> Nullable<Int4>,
        updated_at -> Int8,
        farm_id -> Nullable<Int4>,
    }
}

pub use self::soil_data::*;

// ---------------------------------------------------------
// 2. Struct
// ---------------------------------------------------------
#[derive(Debug, Clone, Default, Queryable, Selectable, Identifiable, Insertable, AsChangeset)]
#[diesel(table_name = soil_data)]
#[diesel(primary_key(soil_data_id))]
#[diesel(treat_none_as_null = true)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct SoilData {
    #[diesel(skip_insertion)]
    pub soil_data_id: i32,
    pub user_id: i32,
    pub b: f64,
    pub cu: f64,
    pub ec: f64,
    pub fe: f64,
    pub k: f64,
    pub mn: f64,
    pub n: f64,
    pub oc: f64,
    pub p: f64,
    pub s: f64,
    pub zn: f64,
    pub confidence: f64,
    pub fertility_class: String,
    pub ph: f64,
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
impl SoilData {
    pub fn find_by_id(conn: &mut PgConnection, id: i32) -> QueryResult<Self> {
        soil_data::table
            .find(id)
            .select(Self::as_select())
            .first(conn)
    }

    pub fn create(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
        diesel::insert_into(soil_data::table)
            .values(row)
            .returning(Self::as_returning())
            .get_result(conn)
    }

    pub fn update(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
        diesel::update(soil_data::table.find(row.soil_data_id))
            .set(row)
            .returning(Self::as_returning())
            .get_result(conn)
    }
}
