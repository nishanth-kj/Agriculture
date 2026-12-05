use crate::models::SubmitOutcome;
use crate::services::job_executor_service::JobExecutorServiceTrait;
use crate::services::job_service::JobServiceTrait;
use std::sync::Arc;
use std::time::Duration;

use diesel::prelude::*;
use serde_json::{json, Value};
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::config::{AppConfig, MAX_ACTIVE_JOBS_PER_USER};
use crate::constants::Status;
use crate::constants::{FarmAction, JobStatus, JobType};
use crate::exceptions::AiError;
use crate::exceptions::AppException;
use crate::models::database::{jobs, soil_data};
use crate::models::database::{AuditLog, Job, SoilData};
use crate::models::{CreateJobRequest, JobDto, ListJobsQuery};
use crate::services::authorize;
use crate::services::record_audit;
use crate::services::{finalize_failure, finalize_success, JobExecutorServiceImpl};
use crate::utils::db::{self, DbPool};
use crate::utils::job_queue as queue;
use crate::utils::job_types::{spec, validate_input};
use crate::utils::metrics;
use crate::utils::AuthUser;
use crate::utils::Page;

/// Job API: submit (with optional bounded inline execution), read, list, cancel.
pub struct JobServiceImpl {
    pool: DbPool,
    executor: Arc<JobExecutorServiceImpl>,
    sync_limiter: Arc<Semaphore>,
    sync_timeout: Duration,
    lease_seconds: i32,
    instance_id: String,
}

impl JobServiceImpl {
    pub fn new(pool: DbPool, executor: Arc<JobExecutorServiceImpl>, config: &AppConfig) -> Self {
        Self {
            pool,
            executor,
            sync_limiter: Arc::new(Semaphore::new(config.ai_sync_max_concurrency)),
            sync_timeout: Duration::from_millis(config.ai_sync_timeout_ms),
            lease_seconds: config.lease_duration_seconds,
            instance_id: format!("api-{}", &Uuid::new_v4().simple().to_string()[..8]),
        }
    }

    /// Runs a just-created job inline if capacity allows. `Ok(None)` = left for workers.
    async fn try_inline(&self, id: Uuid) -> Result<Option<Job>, AppException> {
        let Ok(_permit) = self.sync_limiter.clone().try_acquire_owned() else {
            return Ok(None);
        };
        let worker_id = self.instance_id.clone();
        let lease = self.lease_seconds;
        let wid = worker_id.clone();
        let Some(job) =
            db::run(&self.pool, move |c| queue::claim_by_id(c, id, &wid, lease)).await?
        else {
            return Ok(None);
        };
        let result = tokio::time::timeout(
            self.sync_timeout,
            self.executor.execute(&job, self.sync_timeout),
        )
        .await;
        let wid = worker_id.clone();
        match result {
            Ok(Ok(output)) => {
                let done =
                    db::run(&self.pool, move |c| finalize_success(c, id, &wid, output)).await?;
                metrics::inc(&metrics::JOBS_COMPLETED);
                Ok(done)
            }
            Ok(Err(err @ AiError::Permanent(_))) => {
                let done =
                    db::run(&self.pool, move |c| finalize_failure(c, id, &wid, &err)).await?;
                metrics::inc(&metrics::JOBS_FAILED);
                Ok(done)
            }
            // Retryable error or deadline: hand the job to the workers untouched.
            Ok(Err(_)) | Err(_) => {
                db::run(&self.pool, move |c| queue::release(c, id, &wid)).await?;
                Ok(None)
            }
        }
    }
}

impl JobServiceTrait for JobServiceImpl {
    async fn submit(
        &self,
        actor: AuthUser,
        req: CreateJobRequest,
        idempotency_key: Option<String>,
        wait: bool,
        request_id: Option<String>,
    ) -> Result<SubmitOutcome, AppException> {
        let spec = spec(&req.job_type).ok_or_else(|| {
            AppException::BadRequest(format!("unknown job type `{}`", req.job_type))
        })?;
        let mut input = validate_input(spec.name, &req.input)?;
        if let Some(k) = &idempotency_key {
            if k.is_empty() || k.len() > 200 {
                return Err(AppException::BadRequest(
                    "Idempotency-Key must be 1-200 characters".into(),
                ));
            }
        }
        let farm_id = req.farm_id;
        let (job, created) = db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                authorize(conn, &actor, farm_id, FarmAction::RunAnalysis)?;
                // Quota on new work only: replaying an existing idempotency key is never refused.
                let replay =
                    queue::find_by_key(conn, Some(actor.id), idempotency_key.as_deref())?.is_some();
                if !replay && queue::active_count(conn, actor.id)? >= MAX_ACTIVE_JOBS_PER_USER {
                    return Err(AppException::TooManyRequests);
                }
                if spec.name == JobType::CropYield.value() {
                    attach_soil(conn, farm_id, &mut input)?;
                }
                let (job, created) = queue::enqueue(
                    conn,
                    Job {
                        jobs_id: Uuid::new_v4(),
                        job_type: spec.name.to_string(),
                        farm_id: Some(farm_id),
                        created_by: Some(actor.id),
                        input,
                        max_attempts: spec.max_attempts,
                        priority: spec.priority,
                        idempotency_key,
                        ..Default::default()
                    },
                )?;
                if created {
                    record_audit(
                        conn,
                        AuditLog::new(Some(actor.id), "job.create", "job")
                            .entity(job.jobs_id)
                            .farm(Some(farm_id))
                            .detail(json!({ "job_type": job.job_type }))
                            .request(request_id),
                    )?;
                }
                Ok((job, created))
            })
        })
        .await?;

        if created && wait && spec.sync_allowed {
            if let Some(done) = self.try_inline(job.jobs_id).await? {
                return Ok(outcome(done));
            }
            metrics::inc(&metrics::SYNC_FALLBACKS);
        }
        Ok(outcome(job))
    }

    async fn get(&self, actor: AuthUser, id: Uuid) -> Result<JobDto, AppException> {
        db::run(&self.pool, move |conn| {
            let job = queue::get(conn, id)?.ok_or(AppException::NotFound("job"))?;
            authorize_job(conn, &actor, &job, FarmAction::View)?;
            Ok(job.into())
        })
        .await
    }

    async fn list(&self, actor: AuthUser, q: ListJobsQuery) -> Result<Page<JobDto>, AppException> {
        let limit = q.limit.unwrap_or(20).clamp(1, 100);
        let offset = q.offset.unwrap_or(0).max(0);
        if let Some(s) = &q.status {
            if !JobStatus::ALL.iter().any(|st| st.value() == s) {
                return Err(AppException::BadRequest(format!("unknown status `{s}`")));
            }
        }
        db::run(&self.pool, move |conn| {
            authorize(conn, &actor, q.farm_id, FarmAction::View)?;
            let base = || {
                let mut b = jobs::table.filter(jobs::farm_id.eq(q.farm_id)).into_boxed();
                if let Some(s) = &q.status {
                    b = b.filter(jobs::status.eq(s.clone()));
                }
                b
            };
            let total: i64 = base().count().get_result(conn)?;
            let items = base()
                .order(jobs::created_at.desc())
                .limit(limit)
                .offset(offset)
                .select(Job::as_select())
                .load(conn)?
                .into_iter()
                .map(JobDto::from)
                .collect();
            Ok(Page {
                items,
                total,
                limit,
                offset,
            })
        })
        .await
    }

    async fn cancel(
        &self,
        actor: AuthUser,
        id: Uuid,
        request_id: Option<String>,
    ) -> Result<JobDto, AppException> {
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                let job = queue::get(conn, id)?.ok_or(AppException::NotFound("job"))?;
                authorize_job(conn, &actor, &job, FarmAction::RunAnalysis)?;
                let cancelled = queue::cancel(conn, id)?.ok_or_else(|| {
                    AppException::Conflict(format!(
                        "job is {} and can no longer be cancelled",
                        job.status
                    ))
                })?;
                record_audit(
                    conn,
                    AuditLog::new(Some(actor.id), "job.cancel", "job")
                        .entity(id)
                        .farm(job.farm_id)
                        .request(request_id),
                )?;
                Ok(cancelled.into())
            })
        })
        .await
    }
}

fn outcome(job: Job) -> SubmitOutcome {
    let finished = queue::is_terminal(&job.status);
    SubmitOutcome {
        job: job.into(),
        finished,
    }
}

fn authorize_job(
    conn: &mut PgConnection,
    actor: &AuthUser,
    job: &Job,
    action: FarmAction,
) -> Result<(), AppException> {
    match job.farm_id {
        Some(f) => authorize(conn, actor, f, action)
            .map(|_| ())
            .map_err(|e| match e {
                AppException::NotFound(_) => AppException::NotFound("job"),
                other => other,
            }),
        None if actor.is_admin() || job.created_by == Some(actor.id) => Ok(()),
        None => Err(AppException::NotFound("job")),
    }
}

/// Copies the referenced soil test (same farm only) into the job input as `soil_health`.
fn attach_soil(
    conn: &mut PgConnection,
    farm_id: i32,
    input: &mut Value,
) -> Result<(), AppException> {
    let Some(id) = input.get("soil_test_id").and_then(Value::as_i64) else {
        return Ok(());
    };
    let id = i32::try_from(id).map_err(|_| AppException::NotFound("soil test"))?;
    let row: SoilData = soil_data::table
        .filter(soil_data::soil_data_id.eq(id))
        .filter(soil_data::farm_id.eq(farm_id))
        .filter(soil_data::status.eq(Status::Active.code()))
        .select(SoilData::as_select())
        .first(conn)
        .optional()?
        .ok_or(AppException::NotFound("soil test"))?;
    if let Value::Object(map) = input {
        map.insert(
            "soil_health".into(),
            json!({
                "N": row.n, "P": row.p, "K": row.k, "pH": row.ph, "EC": row.ec, "OC": row.oc,
                "S": row.s, "Zn": row.zn, "Fe": row.fe, "Cu": row.cu, "Mn": row.mn, "B": row.b
            }),
        );
    }
    Ok(())
}
