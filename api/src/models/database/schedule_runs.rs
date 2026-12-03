diesel::table! {
    schedule_runs (schedule_id, fire_time) {
        schedule_id -> Uuid,
        fire_time -> Timestamptz,
        job_id -> Nullable<Uuid>,
        created_at -> Timestamptz,
    }
}

pub use self::schedule_runs::*;
