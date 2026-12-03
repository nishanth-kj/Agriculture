use chrono::{DateTime, Utc};
use diesel::pg::PgConnection;
use diesel::prelude::*;
use uuid::Uuid;

// ---------------------------------------------------------
// 1. Diesel Table Definition
// ---------------------------------------------------------
diesel::table! {
    /// One row per schedule fire; the primary key makes a double fire impossible.
    schedule_runs (schedule_id, fire_time) {
        schedule_id -> Uuid,
        fire_time -> Timestamptz,
        job_id -> Nullable<Uuid>,
        created_at -> Timestamptz,
    }
}

pub use self::schedule_runs::*;

// ---------------------------------------------------------
// 2. Struct
// ---------------------------------------------------------
#[derive(Debug, Clone, Default, Queryable, Selectable, Identifiable, Insertable, AsChangeset)]
#[diesel(table_name = schedule_runs)]
#[diesel(primary_key(schedule_id, fire_time))]
#[diesel(treat_none_as_null = true)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct ScheduleRun {
    pub schedule_id: Uuid,
    pub fire_time: DateTime<Utc>,
    pub job_id: Option<Uuid>,
    #[diesel(skip_insertion)]
    pub created_at: DateTime<Utc>,
}

// ---------------------------------------------------------
// 3. Impl Struct (Query Functions)
// ---------------------------------------------------------
impl ScheduleRun {
    pub fn find_by_id(conn: &mut PgConnection, s_id: Uuid, at: DateTime<Utc>) -> QueryResult<Self> {
        schedule_runs::table
            .find((s_id, at))
            .select(Self::as_select())
            .first(conn)
    }

    /// Records a fire. Returns `false` when this (schedule, fire time) was already recorded.
    pub fn create(conn: &mut PgConnection, row: &Self) -> QueryResult<bool> {
        let inserted = diesel::insert_into(schedule_runs::table)
            .values(row)
            .on_conflict_do_nothing()
            .execute(conn)?;
        Ok(inserted == 1)
    }
}
