// ---------------------------------------------------------
// 1. Diesel Table Definition
// ---------------------------------------------------------
diesel::table! {
    schedules (schedules_id) {
        schedules_id -> Uuid,
        name -> Text,
        farm_id -> Nullable<Int4>,
        job_type -> Int4,
        input -> Jsonb,
        cron_expression -> Text,
        timezone -> Text,
        enabled -> Bool,
        next_run_at -> Timestamptz,
        last_run_at -> Nullable<Timestamptz>,
        created_by -> Nullable<Int4>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

pub use self::schedules::*;

// The struct sits in its own module: `QueryableByName` binds locals named after the
// columns, which would clash with the column re-export above.
mod rows {
    use chrono::{DateTime, Utc};
    use diesel::pg::PgConnection;
    use diesel::prelude::*;
    use serde_json::Value;
    use uuid::Uuid;

    use super::schedules;

    // ---------------------------------------------------------
    // 2. Struct
    // ---------------------------------------------------------
    #[derive(
        Debug,
        Clone,
        Default,
        Queryable,
        QueryableByName,
        Selectable,
        Identifiable,
        Insertable,
        AsChangeset,
    )]
    #[diesel(table_name = schedules)]
    #[diesel(primary_key(schedules_id))]
    #[diesel(treat_none_as_null = true)]
    #[diesel(check_for_backend(diesel::pg::Pg))]
    pub struct Schedule {
        pub schedules_id: Uuid,
        pub name: String,
        pub farm_id: Option<i32>,
        /// `JobType` code.
        pub job_type: i32,
        pub input: Value,
        pub cron_expression: String,
        #[diesel(skip_insertion)]
        pub timezone: String,
        pub enabled: bool,
        pub next_run_at: DateTime<Utc>,
        pub last_run_at: Option<DateTime<Utc>>,
        pub created_by: Option<i32>,
        #[diesel(skip_insertion)]
        pub created_at: DateTime<Utc>,
        #[diesel(skip_insertion)]
        pub updated_at: DateTime<Utc>,
    }

    // ---------------------------------------------------------
    // 3. Impl Struct (Query Functions)
    // ---------------------------------------------------------
    impl Schedule {
        pub fn find_by_id(conn: &mut PgConnection, id: Uuid) -> QueryResult<Option<Self>> {
            schedules::table
                .find(id)
                .select(Self::as_select())
                .first(conn)
                .optional()
        }

        pub fn create(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
            diesel::insert_into(schedules::table)
                .values(row)
                .returning(Self::as_returning())
                .get_result(conn)
        }

        pub fn update(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
            diesel::update(schedules::table.find(row.schedules_id))
                .set(row)
                .returning(Self::as_returning())
                .get_result(conn)
        }
    }
}

pub use rows::*;
