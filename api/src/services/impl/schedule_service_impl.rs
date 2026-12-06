//! Durable scheduler (ADR-0006, #42).
//!
//! A schedule fires by inserting `schedule_runs(schedule_id, fire_time)`; the primary key
//! makes a second insert for the same fire time a no-op, so two `worker-service` replicas
//! can never enqueue the same occurrence twice. Each tick also takes a transaction-level
//! advisory lock so normally only one replica does the work.
//!
//! Misfire policy: if the scheduler was down across several occurrences, only the most
//! recent missed one fires; the next run is computed from "now".

use crate::constants::JobType;
use crate::services::schedule_service::ScheduleServiceTrait;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use diesel::sql_types::{BigInt, Bool, Timestamptz};
use diesel::PgConnection;
use serde_json::json;
use uuid::Uuid;

use crate::config::SCHEDULER_ADVISORY_LOCK_KEY;
use crate::constants::FarmAction;
use crate::exceptions::AppException;
use crate::models::database::{schedule_runs, schedules};
use crate::models::database::{AuditLog, Job, Schedule};
use crate::models::{CreateScheduleRequest, ScheduleDto, UpdateScheduleRequest};
use crate::services::authorize;
use crate::services::record_audit;
use crate::utils::db::{self, DbPool};
use crate::utils::job_queue as queue;
use crate::utils::job_types::{spec, validate_input};
use crate::utils::validate;
use crate::utils::AuthUser;

/// Parses a standard 5-field cron expression (minute hour day-of-month month day-of-week).
/// Use names (`MON-FRI`) for day-of-week to avoid numbering ambiguity.
pub fn parse_cron(expr: &str) -> Result<cron::Schedule, AppException> {
    let fields: Vec<&str> = expr.split_whitespace().collect();
    if fields.len() != 5 {
        return Err(AppException::BadRequest(
            "`cron_expression` must have 5 fields: minute hour day-of-month month day-of-week"
                .into(),
        ));
    }
    cron::Schedule::from_str(&format!("0 {}", fields.join(" ")))
        .map_err(|e| AppException::BadRequest(format!("invalid `cron_expression`: {e}")))
}

pub fn next_fire(schedule: &cron::Schedule, after: DateTime<Utc>) -> Option<DateTime<Utc>> {
    schedule.after(&after).next()
}

/// Fires every due schedule once. Returns the number of jobs enqueued.
pub fn tick(conn: &mut PgConnection, now: DateTime<Utc>) -> Result<usize, AppException> {
    conn.transaction(|conn| {
        #[derive(QueryableByName)]
        struct Locked {
            #[diesel(sql_type = Bool)]
            locked: bool,
        }
        let lock: Locked = diesel::sql_query("SELECT pg_try_advisory_xact_lock($1) AS locked")
            .bind::<BigInt, _>(SCHEDULER_ADVISORY_LOCK_KEY)
            .get_result(conn)?;
        if !lock.locked {
            return Ok(0);
        }
        let due: Vec<Schedule> = diesel::sql_query(
            "SELECT * FROM schedules WHERE enabled AND next_run_at <= $1
             ORDER BY next_run_at LIMIT 100 FOR UPDATE SKIP LOCKED",
        )
        .bind::<Timestamptz, _>(now)
        .load(conn)?;

        let mut fired = 0;
        for s in due {
            let fire_time = s.next_run_at;
            let inserted = diesel::insert_into(schedule_runs::table)
                .values((
                    schedule_runs::schedule_id.eq(s.schedules_id),
                    schedule_runs::fire_time.eq(fire_time),
                ))
                .on_conflict_do_nothing()
                .execute(conn)?;
            let job_spec = JobType::from_code(s.job_type).and_then(spec);
            if inserted == 1 {
                if let Some(job_spec) = job_spec {
                    let (job, _) = queue::enqueue(
                        conn,
                        Job {
                            jobs_id: Uuid::new_v4(),
                            job_type: s.job_type,
                            farm_id: s.farm_id,
                            created_by: s.created_by,
                            input: s.input.clone(),
                            max_attempts: job_spec.max_attempts,
                            priority: job_spec.priority,
                            idempotency_key: Some(format!(
                                "schedule:{}:{}",
                                s.schedules_id,
                                fire_time.timestamp()
                            )),
                            ..Default::default()
                        },
                    )?;
                    diesel::update(schedule_runs::table.find((s.schedules_id, fire_time)))
                        .set(schedule_runs::job_id.eq(job.jobs_id))
                        .execute(conn)?;
                    fired += 1;
                }
            }
            let next = parse_cron(&s.cron_expression)
                .ok()
                .and_then(|c| next_fire(&c, fire_time.max(now)));
            let enabled = next.is_some() && job_spec.is_some();
            diesel::update(schedules::table.find(s.schedules_id))
                .set((
                    schedules::next_run_at.eq(next.unwrap_or(fire_time)),
                    schedules::last_run_at.eq(Some(fire_time)),
                    schedules::enabled.eq(enabled),
                    schedules::updated_at.eq(now),
                ))
                .execute(conn)?;
        }
        Ok(fired)
    })
}

pub struct ScheduleServiceImpl {
    pool: DbPool,
}

struct ValidSchedule {
    name: String,
    /// `JobType` code.
    job_type: i32,
    input: serde_json::Value,
    cron_expression: String,
    next_run_at: DateTime<Utc>,
    enabled: bool,
}

fn validate_schedule(req: CreateScheduleRequest) -> Result<ValidSchedule, AppException> {
    let s = spec(req.job_type)
        .filter(|s| s.schedulable)
        .ok_or_else(|| {
            AppException::BadRequest(format!("job type `{}` cannot be scheduled", req.job_type))
        })?;
    let cron_expression = req
        .cron_expression
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let parsed = parse_cron(&cron_expression)?;
    let next_run_at = next_fire(&parsed, Utc::now())
        .ok_or_else(|| AppException::BadRequest("`cron_expression` never fires".into()))?;
    Ok(ValidSchedule {
        name: validate::text("name", &req.name, 1, 120)?,
        job_type: s.code(),
        input: validate_input(s.name, &req.input)?,
        cron_expression,
        next_run_at,
        enabled: req.enabled.unwrap_or(true),
    })
}

impl ScheduleServiceImpl {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

impl ScheduleServiceTrait for ScheduleServiceImpl {
    async fn list(&self, actor: AuthUser, farm_id: i32) -> Result<Vec<ScheduleDto>, AppException> {
        db::run(&self.pool, move |conn| {
            authorize(conn, &actor, farm_id, FarmAction::VIEW)?;
            Ok(schedules::table
                .filter(schedules::farm_id.eq(farm_id))
                .order(schedules::created_at.asc())
                .select(Schedule::as_select())
                .load(conn)?
                .into_iter()
                .map(ScheduleDto::from)
                .collect())
        })
        .await
    }

    async fn create(
        &self,
        actor: AuthUser,
        farm_id: i32,
        req: CreateScheduleRequest,
        request_id: Option<String>,
    ) -> Result<ScheduleDto, AppException> {
        let v = validate_schedule(req)?;
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                authorize(conn, &actor, farm_id, FarmAction::MANAGE_SCHEDULES)?;
                let row: Schedule = diesel::insert_into(schedules::table)
                    .values(Schedule {
                        schedules_id: Uuid::new_v4(),
                        name: v.name,
                        farm_id: Some(farm_id),
                        job_type: v.job_type,
                        input: v.input,
                        cron_expression: v.cron_expression,
                        enabled: v.enabled,
                        next_run_at: v.next_run_at,
                        created_by: Some(actor.id),
                        ..Default::default()
                    })
                    .returning(Schedule::as_returning())
                    .get_result(conn)?;
                record_audit(
                    conn,
                    AuditLog::new(Some(actor.id), "schedule.create", "schedule")
                        .entity(row.schedules_id)
                        .farm(Some(farm_id))
                        .detail(json!({ "cron": row.cron_expression, "job_type": row.job_type }))
                        .request(request_id),
                )?;
                Ok(row.into())
            })
        })
        .await
    }

    async fn update(
        &self,
        actor: AuthUser,
        farm_id: i32,
        id: Uuid,
        req: UpdateScheduleRequest,
        request_id: Option<String>,
    ) -> Result<ScheduleDto, AppException> {
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                authorize(conn, &actor, farm_id, FarmAction::MANAGE_SCHEDULES)?;
                let current: Schedule = schedules::table
                    .filter(schedules::schedules_id.eq(id))
                    .filter(schedules::farm_id.eq(farm_id))
                    .select(Schedule::as_select())
                    .for_update()
                    .first(conn)
                    .optional()?
                    .ok_or(AppException::NotFound("schedule"))?;
                let v = validate_schedule(CreateScheduleRequest {
                    name: req.name.unwrap_or(current.name),
                    job_type: JobType::from_i32(current.job_type),
                    input: req.input.unwrap_or(current.input),
                    cron_expression: req.cron_expression.unwrap_or(current.cron_expression),
                    enabled: Some(req.enabled.unwrap_or(current.enabled)),
                })?;
                let row: Schedule = diesel::update(schedules::table.find(id))
                    .set((
                        schedules::name.eq(v.name),
                        schedules::input.eq(v.input),
                        schedules::cron_expression.eq(v.cron_expression),
                        schedules::enabled.eq(v.enabled),
                        schedules::next_run_at.eq(v.next_run_at),
                        schedules::updated_at.eq(Utc::now()),
                    ))
                    .returning(Schedule::as_returning())
                    .get_result(conn)?;
                record_audit(
                    conn,
                    AuditLog::new(Some(actor.id), "schedule.update", "schedule")
                        .entity(id)
                        .farm(Some(farm_id))
                        .request(request_id),
                )?;
                Ok(row.into())
            })
        })
        .await
    }

    async fn delete(
        &self,
        actor: AuthUser,
        farm_id: i32,
        id: Uuid,
        request_id: Option<String>,
    ) -> Result<(), AppException> {
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                authorize(conn, &actor, farm_id, FarmAction::MANAGE_SCHEDULES)?;
                let n = diesel::delete(
                    schedules::table
                        .filter(schedules::schedules_id.eq(id))
                        .filter(schedules::farm_id.eq(farm_id)),
                )
                .execute(conn)?;
                if n == 0 {
                    return Err(AppException::NotFound("schedule"));
                }
                record_audit(
                    conn,
                    AuditLog::new(Some(actor.id), "schedule.delete", "schedule")
                        .entity(id)
                        .farm(Some(farm_id))
                        .request(request_id),
                )
            })
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn five_field_cron_only() {
        assert!(parse_cron("0 6 * * *").is_ok());
        assert!(parse_cron("0 6 * * MON-FRI").is_ok());
        assert!(parse_cron("0 0 6 * * *").is_err());
        assert!(parse_cron("not a cron").is_err());
    }

    #[test]
    fn next_fire_is_after_reference() {
        let c = parse_cron("30 6 * * *").unwrap();
        let t = Utc.with_ymd_and_hms(2026, 1, 1, 7, 0, 0).unwrap();
        assert_eq!(
            next_fire(&c, t).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 2, 6, 30, 0).unwrap()
        );
    }
}
