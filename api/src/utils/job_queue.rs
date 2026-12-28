//! PostgreSQL job queue primitives (ADR-0005). All functions are synchronous and run on
//! a pooled connection inside `db::run` / `spawn_blocking`.
//!
//! Safety properties:
//! * **No double execution** — a worker only gets a job through `claim_*`, which flips
//!   `PENDING → RUNNING` in one statement over a `FOR UPDATE SKIP LOCKED` row.
//! * **Fencing** — completion, failure, heartbeat and release all require
//!   `locked_by = <me> AND job_status = Running`, so a worker whose lease expired (and whose
//!   job was handed to someone else) cannot overwrite the new owner's outcome.
//! * **Recovery** — `recover_expired` returns jobs with an expired lease to `PENDING`
//!   (or `DEAD` when attempts are exhausted).

use diesel::prelude::*;
use diesel::sql_types::{Double, Integer, Text, Uuid as SqlUuid};
use diesel::PgConnection;
use serde_json::Value;
use uuid::Uuid;

use crate::config::{QUEUE_DEFAULT_BACKOFF_SECONDS, QUEUE_MAX_BACKOFF_SECONDS};
use crate::constants::JobStatus;
use crate::exceptions::AppException;
use crate::models::database::jobs;
use crate::models::database::Job;

/// `status` is a `JobStatus` code.
pub fn is_terminal(status: i32) -> bool {
    matches!(
        JobStatus::from_code(status),
        Some(JobStatus::COMPLETED | JobStatus::FAILED | JobStatus::DEAD | JobStatus::CANCELLED)
    )
}

/// Inserts a job. With an idempotency key, a repeat call returns the existing job
/// (`created = false`); a repeat with a different type or input is a `409`.
pub fn enqueue(conn: &mut PgConnection, mut new: Job) -> Result<(Job, bool), AppException> {
    // Every new job starts pending; the status is owned by the queue, not the caller.
    new.job_status = JobStatus::PENDING.code();
    if let Some(existing) = find_by_key(conn, new.created_by, new.idempotency_key.as_deref())? {
        return same_request(existing, &new).map(|j| (j, false));
    }
    let inserted: Option<Job> = diesel::insert_into(jobs::table)
        .values(&new)
        .on_conflict_do_nothing()
        .returning(Job::as_returning())
        .get_result(conn)
        .optional()?;
    match inserted {
        Some(job) => Ok((job, true)),
        // Lost a race with a concurrent request carrying the same key.
        None => {
            let existing = find_by_key(conn, new.created_by, new.idempotency_key.as_deref())?
                .ok_or_else(|| {
                    AppException::Internal("job insert conflicted but no row found".into())
                })?;
            same_request(existing, &new).map(|j| (j, false))
        }
    }
}

fn same_request(existing: Job, new: &Job) -> Result<Job, AppException> {
    if existing.job_type == new.job_type
        && existing.input == new.input
        && existing.farm_id == new.farm_id
    {
        Ok(existing)
    } else {
        Err(AppException::Conflict(
            "Idempotency-Key was already used for a different request".into(),
        ))
    }
}

pub fn find_by_key(
    conn: &mut PgConnection,
    created_by: Option<i32>,
    key: Option<&str>,
) -> Result<Option<Job>, AppException> {
    let Some(key) = key else { return Ok(None) };
    let mut q = jobs::table
        .filter(jobs::idempotency_key.eq(key))
        .into_boxed();
    q = match created_by {
        Some(c) => q.filter(jobs::created_by.eq(c)),
        None => q.filter(jobs::created_by.is_null()),
    };
    Ok(q.select(Job::as_select()).first(conn).optional()?)
}

/// Claims the next due job, or `None` when the queue is empty.
pub fn claim_next(
    conn: &mut PgConnection,
    worker_id: &str,
    lease_seconds: i32,
) -> Result<Option<Job>, AppException> {
    Ok(diesel::sql_query(
        "UPDATE jobs SET job_status = $3, locked_by = $1,
                lease_expires_at = now() + make_interval(secs => $2),
                attempts = attempts + 1, started_at = coalesce(started_at, now()),
                updated_at = now()
         WHERE jobs_id = (
             SELECT jobs_id FROM jobs
             WHERE job_status = $4 AND run_at <= now()
             ORDER BY priority DESC, run_at, created_at
             LIMIT 1
             FOR UPDATE SKIP LOCKED)
         RETURNING *",
    )
    .bind::<Text, _>(worker_id)
    .bind::<Double, _>(f64::from(lease_seconds))
    .bind::<Integer, _>(JobStatus::RUNNING.code())
    .bind::<Integer, _>(JobStatus::PENDING.code())
    .get_result::<Job>(conn)
    .optional()?)
}

/// Claims one specific `PENDING` job (inline `?wait=true` path).
pub fn claim_by_id(
    conn: &mut PgConnection,
    id: Uuid,
    worker_id: &str,
    lease_seconds: i32,
) -> Result<Option<Job>, AppException> {
    Ok(diesel::sql_query(
        "UPDATE jobs SET job_status = $4, locked_by = $1,
                lease_expires_at = now() + make_interval(secs => $2),
                attempts = attempts + 1, started_at = coalesce(started_at, now()),
                updated_at = now()
         WHERE jobs_id = (
             SELECT jobs_id FROM jobs WHERE jobs_id = $3 AND job_status = $5
             FOR UPDATE SKIP LOCKED)
         RETURNING *",
    )
    .bind::<Text, _>(worker_id)
    .bind::<Double, _>(f64::from(lease_seconds))
    .bind::<SqlUuid, _>(id)
    .bind::<Integer, _>(JobStatus::RUNNING.code())
    .bind::<Integer, _>(JobStatus::PENDING.code())
    .get_result::<Job>(conn)
    .optional()?)
}

/// Extends the lease. `false` means the lease was lost (expired and reclaimed).
pub fn heartbeat(
    conn: &mut PgConnection,
    id: Uuid,
    worker_id: &str,
    lease_seconds: i32,
) -> Result<bool, AppException> {
    let n = diesel::sql_query(
        "UPDATE jobs SET lease_expires_at = now() + make_interval(secs => $1), updated_at = now()
         WHERE jobs_id = $2 AND locked_by = $3 AND job_status = $4",
    )
    .bind::<Double, _>(f64::from(lease_seconds))
    .bind::<SqlUuid, _>(id)
    .bind::<Text, _>(worker_id)
    .bind::<Integer, _>(JobStatus::RUNNING.code())
    .execute(conn)?;
    Ok(n == 1)
}

/// Locks the job row if this worker still owns it. Used at the start of the
/// finalize transaction so side effects only happen for the current lease holder.
pub fn lock_owned(
    conn: &mut PgConnection,
    id: Uuid,
    worker_id: &str,
) -> Result<Option<Job>, AppException> {
    Ok(jobs::table
        .filter(jobs::jobs_id.eq(id))
        .filter(jobs::locked_by.eq(worker_id))
        .filter(jobs::job_status.eq(JobStatus::RUNNING.code()))
        .select(Job::as_select())
        .for_update()
        .first(conn)
        .optional()?)
}

pub fn mark_completed(
    conn: &mut PgConnection,
    id: Uuid,
    worker_id: &str,
    result: Value,
) -> Result<Option<Job>, AppException> {
    let now = chrono::Utc::now();
    Ok(diesel::update(
        jobs::table
            .filter(jobs::jobs_id.eq(id))
            .filter(jobs::locked_by.eq(worker_id))
            .filter(jobs::job_status.eq(JobStatus::RUNNING.code())),
    )
    .set((
        jobs::job_status.eq(JobStatus::COMPLETED.code()),
        jobs::result.eq(Some(result)),
        jobs::error.eq(None::<String>),
        jobs::locked_by.eq(None::<String>),
        jobs::lease_expires_at.eq(None::<chrono::DateTime<chrono::Utc>>),
        jobs::finished_at.eq(Some(now)),
        jobs::updated_at.eq(now),
    ))
    .returning(Job::as_returning())
    .get_result(conn)
    .optional()?)
}

/// Exponential backoff: base * 2^(attempt-1), capped.
pub fn backoff_seconds(attempts: i32) -> i64 {
    let exp = (attempts.max(1) - 1).min(20) as u32;
    (i64::from(QUEUE_DEFAULT_BACKOFF_SECONDS) * 2_i64.pow(exp)).min(QUEUE_MAX_BACKOFF_SECONDS)
}

/// Status a failed attempt moves to.
pub fn status_after_failure(attempts: i32, max_attempts: i32, retryable: bool) -> JobStatus {
    if !retryable {
        JobStatus::FAILED
    } else if attempts < max_attempts {
        JobStatus::PENDING
    } else {
        JobStatus::DEAD
    }
}

/// Records a failed attempt: retry later (`PENDING` + backoff), `FAILED` (not retryable)
/// or `DEAD` (attempts exhausted).
pub fn mark_failed(
    conn: &mut PgConnection,
    job: &Job,
    worker_id: &str,
    error: &str,
    retryable: bool,
) -> Result<Option<Job>, AppException> {
    let now = chrono::Utc::now();
    let status = status_after_failure(job.attempts, job.max_attempts, retryable);
    let run_at = if status == JobStatus::PENDING {
        now + chrono::Duration::seconds(backoff_seconds(job.attempts))
    } else {
        job.run_at
    };
    let finished = if status == JobStatus::PENDING {
        None
    } else {
        Some(now)
    };
    let error: String = error.chars().take(2000).collect();
    Ok(diesel::update(
        jobs::table
            .filter(jobs::jobs_id.eq(job.jobs_id))
            .filter(jobs::locked_by.eq(worker_id))
            .filter(jobs::job_status.eq(JobStatus::RUNNING.code())),
    )
    .set((
        jobs::job_status.eq(status.code()),
        jobs::error.eq(Some(error)),
        jobs::run_at.eq(run_at),
        jobs::locked_by.eq(None::<String>),
        jobs::lease_expires_at.eq(None::<chrono::DateTime<chrono::Utc>>),
        jobs::finished_at.eq(finished),
        jobs::updated_at.eq(now),
    ))
    .returning(Job::as_returning())
    .get_result(conn)
    .optional()?)
}

/// Gives a job back to the queue immediately (inline path ran out of time).
pub fn release(
    conn: &mut PgConnection,
    id: Uuid,
    worker_id: &str,
) -> Result<Option<Job>, AppException> {
    let now = chrono::Utc::now();
    Ok(diesel::update(
        jobs::table
            .filter(jobs::jobs_id.eq(id))
            .filter(jobs::locked_by.eq(worker_id))
            .filter(jobs::job_status.eq(JobStatus::RUNNING.code())),
    )
    .set((
        jobs::job_status.eq(JobStatus::PENDING.code()),
        jobs::run_at.eq(now),
        jobs::locked_by.eq(None::<String>),
        jobs::lease_expires_at.eq(None::<chrono::DateTime<chrono::Utc>>),
        jobs::updated_at.eq(now),
    ))
    .returning(Job::as_returning())
    .get_result(conn)
    .optional()?)
}

/// Returns jobs whose worker vanished (lease expired) to the queue. Returns how many.
pub fn recover_expired(conn: &mut PgConnection) -> Result<usize, AppException> {
    Ok(diesel::sql_query(
        "UPDATE jobs SET
             job_status = CASE WHEN attempts >= max_attempts THEN $1 ELSE $2 END,
             error = 'lease expired: worker stopped responding',
             finished_at = CASE WHEN attempts >= max_attempts THEN now() ELSE NULL END,
             run_at = now(), locked_by = NULL, lease_expires_at = NULL, updated_at = now()
         WHERE jobs_id IN (
             SELECT jobs_id FROM jobs
             WHERE job_status = $3 AND lease_expires_at < now()
             FOR UPDATE SKIP LOCKED)",
    )
    .bind::<Integer, _>(JobStatus::DEAD.code())
    .bind::<Integer, _>(JobStatus::PENDING.code())
    .bind::<Integer, _>(JobStatus::RUNNING.code())
    .execute(conn)?)
}

/// Cancels a job that has not started. Returns `None` if it is not `PENDING`.
pub fn cancel(conn: &mut PgConnection, id: Uuid) -> Result<Option<Job>, AppException> {
    let now = chrono::Utc::now();
    Ok(diesel::update(
        jobs::table
            .filter(jobs::jobs_id.eq(id))
            .filter(jobs::job_status.eq(JobStatus::PENDING.code())),
    )
    .set((
        jobs::job_status.eq(JobStatus::CANCELLED.code()),
        jobs::finished_at.eq(Some(now)),
        jobs::updated_at.eq(now),
    ))
    .returning(Job::as_returning())
    .get_result(conn)
    .optional()?)
}

pub fn get(conn: &mut PgConnection, id: Uuid) -> Result<Option<Job>, AppException> {
    Ok(jobs::table
        .find(id)
        .select(Job::as_select())
        .first(conn)
        .optional()?)
}

/// Jobs a user has waiting or running (the per-user quota counts these).
pub fn active_count(conn: &mut PgConnection, user_id: i32) -> Result<i64, AppException> {
    Ok(jobs::table
        .filter(jobs::created_by.eq(user_id))
        .filter(jobs::job_status.eq_any([JobStatus::PENDING.code(), JobStatus::RUNNING.code()]))
        .count()
        .get_result(conn)?)
}

/// Deletes up to `batch` finished jobs older than `days`. Stored results (soil tests,
/// crop predictions) keep their data: their `job_id` becomes NULL.
pub fn purge_finished(
    conn: &mut PgConnection,
    days: i32,
    batch: i64,
) -> Result<usize, AppException> {
    Ok(diesel::sql_query(
        "DELETE FROM jobs WHERE jobs_id IN (
             SELECT jobs_id FROM jobs
             WHERE job_status = ANY($3)
               AND finished_at < now() - make_interval(days => $1)
             LIMIT $2
             FOR UPDATE SKIP LOCKED)",
    )
    .bind::<diesel::sql_types::Integer, _>(days)
    .bind::<diesel::sql_types::BigInt, _>(batch)
    .bind::<diesel::sql_types::Array<Integer>, _>(
        [
            JobStatus::COMPLETED,
            JobStatus::FAILED,
            JobStatus::DEAD,
            JobStatus::CANCELLED,
        ]
        .map(|s| s.code())
        .to_vec(),
    )
    .execute(conn)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_grows_and_caps() {
        assert_eq!(backoff_seconds(1), 10);
        assert_eq!(backoff_seconds(2), 20);
        assert_eq!(backoff_seconds(3), 40);
        assert_eq!(backoff_seconds(30), QUEUE_MAX_BACKOFF_SECONDS);
    }

    #[test]
    fn failure_transitions() {
        assert_eq!(status_after_failure(1, 3, true), JobStatus::PENDING);
        assert_eq!(status_after_failure(3, 3, true), JobStatus::DEAD);
        assert_eq!(status_after_failure(1, 3, false), JobStatus::FAILED);
    }
}
