use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::models::database::Schedule;

// ---------- Schedules ----------

#[derive(Debug, Serialize, ToSchema)]
pub struct ScheduleDto {
    pub id: Uuid,
    pub name: String,
    pub farm_id: Option<i32>,
    /// `JobType` code.
    pub job_type: i32,
    #[schema(value_type = Object)]
    pub input: Value,
    /// Standard 5-field cron (minute hour day-of-month month day-of-week), evaluated in UTC.
    pub cron_expression: String,
    pub timezone: String,
    pub enabled: bool,
    pub next_run_at: DateTime<Utc>,
    pub last_run_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl From<Schedule> for ScheduleDto {
    fn from(r: Schedule) -> Self {
        Self {
            id: r.schedules_id,
            name: r.name,
            farm_id: r.farm_id,
            job_type: r.job_type,
            input: r.input,
            cron_expression: r.cron_expression,
            timezone: r.timezone,
            enabled: r.enabled,
            next_run_at: r.next_run_at,
            last_run_at: r.last_run_at,
            created_at: r.created_at,
        }
    }
}
