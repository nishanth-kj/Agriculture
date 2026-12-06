// ---------------------------------------------------------
// 1. Diesel Table Definition
// ---------------------------------------------------------
diesel::table! {
    jobs (jobs_id) {
        jobs_id -> Uuid,
        job_type -> Int4,
        job_status -> Int4,
        farm_id -> Nullable<Int4>,
        created_by -> Nullable<Int4>,
        input -> Jsonb,
        result -> Nullable<Jsonb>,
        error -> Nullable<Text>,
        attempts -> Int4,
        max_attempts -> Int4,
        priority -> Int4,
        run_at -> Timestamptz,
        locked_by -> Nullable<Text>,
        lease_expires_at -> Nullable<Timestamptz>,
        idempotency_key -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        started_at -> Nullable<Timestamptz>,
        finished_at -> Nullable<Timestamptz>,
    }
}

pub use self::jobs::*;

// The struct sits in its own module: `QueryableByName` binds locals named after the
// columns, which would clash with the column re-export above.
mod rows {
    use chrono::{DateTime, Utc};
    use diesel::pg::PgConnection;
    use diesel::prelude::*;
    use serde_json::Value;
    use uuid::Uuid;

    use super::jobs;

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
    #[diesel(table_name = jobs)]
    #[diesel(primary_key(jobs_id))]
    #[diesel(treat_none_as_null = true)]
    #[diesel(check_for_backend(diesel::pg::Pg))]
    pub struct Job {
        pub jobs_id: Uuid,
        /// `JobType` code.
        pub job_type: i32,
        /// `JobStatus` code; `queue::enqueue` sets it to `Pending`.
        pub job_status: i32,
        pub farm_id: Option<i32>,
        pub created_by: Option<i32>,
        pub input: Value,
        pub result: Option<Value>,
        pub error: Option<String>,
        #[diesel(skip_insertion)]
        pub attempts: i32,
        pub max_attempts: i32,
        pub priority: i32,
        #[diesel(skip_insertion)]
        pub run_at: DateTime<Utc>,
        pub locked_by: Option<String>,
        pub lease_expires_at: Option<DateTime<Utc>>,
        pub idempotency_key: Option<String>,
        #[diesel(skip_insertion)]
        pub created_at: DateTime<Utc>,
        #[diesel(skip_insertion)]
        pub updated_at: DateTime<Utc>,
        pub started_at: Option<DateTime<Utc>>,
        pub finished_at: Option<DateTime<Utc>>,
    }

    // ---------------------------------------------------------
    // 3. Impl Struct (Query Functions)
    // ---------------------------------------------------------
    impl Job {
        pub fn find_by_id(conn: &mut PgConnection, id: Uuid) -> QueryResult<Option<Self>> {
            jobs::table
                .find(id)
                .select(Self::as_select())
                .first(conn)
                .optional()
        }

        /// Inserts a new `PENDING` job (status, attempts, run_at and timestamps use the
        /// database defaults).
        pub fn create(conn: &mut PgConnection, row: &Self) -> QueryResult<Self> {
            diesel::insert_into(jobs::table)
                .values(row)
                .returning(Self::as_returning())
                .get_result(conn)
        }
    }
}

pub use rows::*;
