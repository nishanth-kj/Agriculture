diesel::table! {
    schedules (id) {
        id -> Uuid,
        name -> Text,
        farm_id -> Nullable<Int4>,
        job_type -> Text,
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

// Row structs sit in their own module: `QueryableByName` binds locals named after the
// columns, which would clash with the column re-export above.
mod rows {
    use chrono::{DateTime, Utc};
    use diesel::prelude::*;
    use serde_json::Value;
    use uuid::Uuid;

    use super::schedules;

    #[derive(Debug, Clone, Queryable, QueryableByName, Selectable)]
    #[diesel(table_name = schedules, check_for_backend(diesel::pg::Pg))]
    pub struct ScheduleRow {
        pub id: Uuid,
        pub name: String,
        pub farm_id: Option<i32>,
        pub job_type: String,
        pub input: Value,
        pub cron_expression: String,
        pub timezone: String,
        pub enabled: bool,
        pub next_run_at: DateTime<Utc>,
        pub last_run_at: Option<DateTime<Utc>>,
        pub created_by: Option<i32>,
        pub created_at: DateTime<Utc>,
        pub updated_at: DateTime<Utc>,
    }

    #[derive(Debug, Insertable)]
    #[diesel(table_name = schedules)]
    pub struct NewSchedule {
        pub id: Uuid,
        pub name: String,
        pub farm_id: Option<i32>,
        pub job_type: String,
        pub input: Value,
        pub cron_expression: String,
        pub enabled: bool,
        pub next_run_at: DateTime<Utc>,
        pub created_by: Option<i32>,
    }
}

pub use rows::*;
