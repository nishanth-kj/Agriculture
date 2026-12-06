use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::{watch, Semaphore};
use tracing::{error, info, warn, Instrument};

use crate::config::{WorkerSettings, JOB_PURGE_BATCH, JOB_PURGE_INTERVAL_MS, JOB_RETENTION_DAYS};
use crate::exceptions::AiError;
use crate::models::database::Job;
use crate::services::job_executor_service::JobExecutorServiceTrait;
use crate::services::worker_service::WorkerServiceTrait;
use crate::services::{finalize_failure, finalize_success, tick, JobExecutorServiceImpl};
use crate::utils::db::{self, DbPool};
use crate::utils::job_queue as queue;

#[derive(Clone)]
pub struct WorkerServiceImpl {
    pool: DbPool,
    executor: Arc<JobExecutorServiceImpl>,
    settings: WorkerSettings,
}

impl WorkerServiceImpl {
    pub fn new(
        pool: DbPool,
        executor: Arc<JobExecutorServiceImpl>,
        settings: WorkerSettings,
    ) -> Self {
        Self {
            pool,
            executor,
            settings,
        }
    }
}

impl WorkerServiceTrait for WorkerServiceImpl {
    async fn run_job_workers(&self, mut shutdown: watch::Receiver<bool>) {
        let settings = &self.settings;
        let slots = Arc::new(Semaphore::new(settings.concurrency));
        info!(worker_id = %settings.worker_id, concurrency = settings.concurrency, "job workers started");
        loop {
            if *shutdown.borrow() {
                break;
            }
            let permit = tokio::select! {
                p = slots.clone().acquire_owned() => match p { Ok(p) => p, Err(_) => break },
                _ = shutdown.changed() => break,
            };
            let wid = settings.worker_id.clone();
            let lease = settings.lease_seconds;
            match db::run(&self.pool, move |c| queue::claim_next(c, &wid, lease)).await {
                Ok(Some(job)) => {
                    let pool = self.pool.clone();
                    let executor = self.executor.clone();
                    let settings = settings.clone();
                    let span = tracing::info_span!(
                        "job",
                        job_id = %job.jobs_id,
                        job_type = %job.job_type,
                        attempt = job.attempts
                    );
                    tokio::spawn(async move {
                        process(pool, executor, settings, job)
                            .instrument(span)
                            .await;
                        drop(permit);
                    });
                }
                Ok(None) => {
                    drop(permit);
                    if sleep_or_shutdown(settings.poll_interval, &mut shutdown).await {
                        break;
                    }
                }
                Err(e) => {
                    drop(permit);
                    warn!(error = %e, "claim failed; retrying after poll interval");
                    if sleep_or_shutdown(settings.poll_interval, &mut shutdown).await {
                        break;
                    }
                }
            }
        }
        info!("job workers draining in-flight jobs");
        let all = settings.concurrency as u32;
        if tokio::time::timeout(settings.drain_timeout, slots.acquire_many(all))
            .await
            .is_err()
        {
            warn!(
                "drain timeout reached; unfinished jobs will be recovered when their lease expires"
            );
        }
        info!("job workers stopped");
    }

    async fn run_sweeper(&self, interval: Duration, mut shutdown: watch::Receiver<bool>) {
        loop {
            match db::run(&self.pool, queue::recover_expired).await {
                Ok(0) => {}
                Ok(n) => warn!(recovered = n, "recovered jobs with expired leases"),
                Err(e) => warn!(error = %e, "lease sweep failed"),
            }
            if sleep_or_shutdown(interval, &mut shutdown).await {
                break;
            }
        }
    }

    async fn run_scheduler(&self, interval: Duration, mut shutdown: watch::Receiver<bool>) {
        info!("scheduler started");
        let purge_every = Duration::from_millis(JOB_PURGE_INTERVAL_MS);
        let mut last_purge: Option<Instant> = None;
        loop {
            match db::run(&self.pool, |c| tick(c, chrono::Utc::now())).await {
                Ok(0) => {}
                Ok(n) => info!(fired = n, "schedules fired"),
                Err(e) => warn!(error = %e, "scheduler tick failed"),
            }
            // Retention: finished jobs older than JOB_RETENTION_DAYS, in batches.
            if last_purge.is_none_or(|t| t.elapsed() >= purge_every) {
                last_purge = Some(Instant::now());
                match db::run(&self.pool, |c| {
                    queue::purge_finished(c, JOB_RETENTION_DAYS, JOB_PURGE_BATCH)
                })
                .await
                {
                    Ok(0) => {}
                    Ok(n) => info!(deleted = n, "expired jobs deleted"),
                    Err(e) => warn!(error = %e, "job retention pass failed"),
                }
            }
            if sleep_or_shutdown(interval, &mut shutdown).await {
                break;
            }
        }
    }
}

/// Sleeps for `d` unless shutdown is requested first. Returns true on shutdown.
async fn sleep_or_shutdown(d: Duration, shutdown: &mut watch::Receiver<bool>) -> bool {
    if *shutdown.borrow() {
        return true;
    }
    tokio::select! {
        _ = tokio::time::sleep(d) => *shutdown.borrow(),
        _ = shutdown.changed() => true,
    }
}

async fn process(
    pool: DbPool,
    executor: Arc<JobExecutorServiceImpl>,
    settings: WorkerSettings,
    job: Job,
) {
    let id = job.jobs_id;
    info!("job started");

    // Heartbeat keeps the lease alive while the AI call runs.
    let hb_pool = pool.clone();
    let hb_settings = settings.clone();
    let heartbeat = tokio::spawn(async move {
        let mut tick = tokio::time::interval(hb_settings.heartbeat_interval);
        tick.tick().await;
        loop {
            tick.tick().await;
            let wid = hb_settings.worker_id.clone();
            let lease = hb_settings.lease_seconds;
            match db::run(&hb_pool, move |c| queue::heartbeat(c, id, &wid, lease)).await {
                Ok(true) => {}
                Ok(false) => {
                    warn!(job_id = %id, "lease lost; result of this attempt will be discarded");
                    break;
                }
                Err(e) => warn!(job_id = %id, error = %e, "heartbeat failed"),
            }
        }
    });

    let outcome = match tokio::time::timeout(
        settings.job_timeout,
        executor.execute(&job, settings.job_timeout),
    )
    .await
    {
        Ok(r) => r,
        Err(_) => Err(AiError::Retryable("job timed out".into())),
    };
    heartbeat.abort();

    let wid = settings.worker_id.clone();
    let result = match outcome {
        Ok(output) => db::run(&pool, move |c| finalize_success(c, id, &wid, output)).await,
        Err(err) => {
            warn!(error = %err, "job attempt failed");
            db::run(&pool, move |c| finalize_failure(c, id, &wid, &err)).await
        }
    };
    match result {
        Ok(Some(j)) => info!(status = %j.job_status, "job finished"),
        Ok(None) => warn!("job no longer owned by this worker; outcome discarded"),
        Err(e) => error!(error = %e, "failed to record job outcome; lease expiry will retry it"),
    }
}
