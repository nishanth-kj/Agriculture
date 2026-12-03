diesel::table! {
    jobs (id) {
        id -> Uuid,
        job_type -> Text,
        status -> Text,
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

// Row structs sit in their own module: `QueryableByName` binds locals named after the
// columns, which would clash with the column re-export above.
mod rows {
    use chrono::{DateTime, Utc};
    use diesel::prelude::*;
    use serde_json::Value;
    use uuid::Uuid;

    use super::jobs;

    #[derive(Debug, Clone, Queryable, QueryableByName, Selectable)]
    #[diesel(table_name = jobs, check_for_backend(diesel::pg::Pg))]
    pub struct JobRow {
        pub id: Uuid,
        pub job_type: String,
        pub status: String,
        pub farm_id: Option<i32>,
        pub created_by: Option<i32>,
        pub input: Value,
        pub result: Option<Value>,
        pub error: Option<String>,
        pub attempts: i32,
        pub max_attempts: i32,
        pub priority: i32,
        pub run_at: DateTime<Utc>,
        pub locked_by: Option<String>,
        pub lease_expires_at: Option<DateTime<Utc>>,
        pub idempotency_key: Option<String>,
        pub created_at: DateTime<Utc>,
        pub updated_at: DateTime<Utc>,
        pub started_at: Option<DateTime<Utc>>,
        pub finished_at: Option<DateTime<Utc>>,
    }

    #[derive(Debug, Clone, Insertable)]
    #[diesel(table_name = jobs)]
    pub struct NewJob {
        pub id: Uuid,
        pub job_type: String,
        pub farm_id: Option<i32>,
        pub created_by: Option<i32>,
        pub input: Value,
        pub max_attempts: i32,
        pub priority: i32,
        pub idempotency_key: Option<String>,
    }
}

pub use rows::*;
