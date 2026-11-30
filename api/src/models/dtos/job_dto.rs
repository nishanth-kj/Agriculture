use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::models::entities::{JobRow, NotificationRow, ScheduleRow};

#[derive(Debug, Serialize, ToSchema)]
pub struct JobDto {
    pub id: Uuid,
    pub job_type: String,
    /// `PENDING`, `RUNNING`, `COMPLETED`, `FAILED`, `DEAD` or `CANCELLED`.
    pub status: String,
    pub farm_id: Option<i32>,
    #[schema(value_type = Object)]
    pub input: Value,
    #[schema(value_type = Option<Object>)]
    pub result: Option<Value>,
    pub error: Option<String>,
    pub attempts: i32,
    pub max_attempts: i32,
    pub run_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
}

impl From<JobRow> for JobDto {
    fn from(r: JobRow) -> Self {
        Self {
            id: r.id,
            job_type: r.job_type,
            status: r.status,
            farm_id: r.farm_id,
            input: r.input,
            result: r.result,
            error: r.error,
            attempts: r.attempts,
            max_attempts: r.max_attempts,
            run_at: r.run_at,
            created_at: r.created_at,
            updated_at: r.updated_at,
            started_at: r.started_at,
            finished_at: r.finished_at,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateJobRequest {
    /// One of the types listed by `GET /api/v1/jobs/types`.
    pub job_type: String,
    pub farm_id: i32,
    #[schema(value_type = Object)]
    pub input: Value,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct WaitQuery {
    /// Try to run the job inline and return its result (bounded by `AI_SYNC_TIMEOUT_MS`).
    /// Falls back to `202` + `PENDING` when no capacity is free or the deadline passes.
    pub wait: Option<bool>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListJobsQuery {
    pub farm_id: i32,
    pub status: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct JobTypeDto {
    pub job_type: &'static str,
    pub description: &'static str,
    pub sync_allowed: bool,
    pub schedulable: bool,
    pub max_attempts: i32,
}

// ---------- Schedules ----------

#[derive(Debug, Serialize, ToSchema)]
pub struct ScheduleDto {
    pub id: Uuid,
    pub name: String,
    pub farm_id: Option<i32>,
    pub job_type: String,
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

impl From<ScheduleRow> for ScheduleDto {
    fn from(r: ScheduleRow) -> Self {
        Self {
            id: r.id,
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

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateScheduleRequest {
    pub name: String,
    pub job_type: String,
    #[schema(value_type = Object)]
    pub input: Value,
    pub cron_expression: String,
    pub enabled: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateScheduleRequest {
    pub name: Option<String>,
    #[schema(value_type = Option<Object>)]
    pub input: Option<Value>,
    pub cron_expression: Option<String>,
    pub enabled: Option<bool>,
}

// ---------- Notifications ----------

#[derive(Debug, Serialize, ToSchema)]
pub struct NotificationDto {
    pub id: i64,
    pub farm_id: Option<i32>,
    pub title: String,
    pub body: String,
    pub job_id: Option<Uuid>,
    pub read_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl From<NotificationRow> for NotificationDto {
    fn from(r: NotificationRow) -> Self {
        Self {
            id: r.id,
            farm_id: r.farm_id,
            title: r.title,
            body: r.body,
            job_id: r.job_id,
            read_at: r.read_at,
            created_at: r.created_at,
        }
    }
}
