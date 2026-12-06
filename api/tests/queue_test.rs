//! Queue and scheduler correctness under concurrency, against a real PostgreSQL.

mod common;

use agriculture_api::constants::{FarmRole, JobStatus, JobType};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use agriculture_api::config::WorkerSettings;
use agriculture_api::models::database::Job;
use agriculture_api::models::database::{jobs, notifications, schedule_runs};
use agriculture_api::services::tick;
use agriculture_api::services::{finalize_success, JobExecutorServiceImpl};
use agriculture_api::services::{WorkerServiceImpl, WorkerServiceTrait};
use agriculture_api::utils::job_queue as queue;
use common::{FakeAi, TestDb};

fn new_job(job_type: JobType, farm_id: Option<i32>, input: serde_json::Value) -> Job {
    Job {
        jobs_id: Uuid::new_v4(),
        job_type: job_type.code(),
        farm_id,
        created_by: None,
        input,
        max_attempts: 3,
        priority: 0,
        idempotency_key: None,
        ..Default::default()
    }
}

#[test]
fn concurrent_claims_never_hand_out_a_job_twice() {
    let Some(db) = TestDb::new() else { return };
    const JOBS: usize = 60;
    const WORKERS: usize = 8;
    {
        let mut conn = db.conn();
        for i in 0..JOBS {
            queue::enqueue(
                &mut conn,
                new_job(
                    JobType::ASSISTANT_CHAT,
                    None,
                    json!({ "message": format!("m{i}") }),
                ),
            )
            .unwrap();
        }
    }
    let seen = Arc::new(Mutex::new(Vec::<Uuid>::new()));
    let handles: Vec<_> = (0..WORKERS)
        .map(|w| {
            let pool = db.pool.clone();
            let seen = seen.clone();
            std::thread::spawn(move || {
                let mut conn = pool.get().unwrap();
                let wid = format!("w{w}");
                while let Some(job) = queue::claim_next(&mut conn, &wid, 30).unwrap() {
                    seen.lock().unwrap().push(job.jobs_id);
                    let done =
                        finalize_success(&mut conn, job.jobs_id, &wid, json!({ "output": {} }))
                            .unwrap();
                    assert!(done.is_some(), "owner can complete its job");
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let seen = seen.lock().unwrap();
    let unique: HashSet<_> = seen.iter().collect();
    assert_eq!(seen.len(), JOBS, "every job claimed exactly once");
    assert_eq!(unique.len(), JOBS);
    let completed: i64 = jobs::table
        .filter(jobs::job_status.eq(JobStatus::COMPLETED.code()))
        .count()
        .get_result(&mut db.conn())
        .unwrap();
    assert_eq!(completed as usize, JOBS);
}

#[test]
fn expired_lease_is_recovered_and_old_owner_is_fenced_out() {
    let Some(db) = TestDb::new() else { return };
    let mut conn = db.conn();
    let (job, _) = queue::enqueue(
        &mut conn,
        new_job(JobType::ASSISTANT_CHAT, None, json!({ "message": "hi" })),
    )
    .unwrap();

    // Worker A claims with a 1 s lease and then "crashes" (no heartbeat).
    let claimed = queue::claim_next(&mut conn, "worker-a", 1)
        .unwrap()
        .unwrap();
    assert_eq!(claimed.jobs_id, job.jobs_id);
    assert_eq!(claimed.attempts, 1);
    std::thread::sleep(Duration::from_millis(1500));

    assert_eq!(queue::recover_expired(&mut conn).unwrap(), 1);
    let j = queue::get(&mut conn, job.jobs_id).unwrap().unwrap();
    assert_eq!(j.job_status, JobStatus::PENDING.code());

    // Worker B takes it over.
    let b = queue::claim_next(&mut conn, "worker-b", 30)
        .unwrap()
        .unwrap();
    assert_eq!(b.attempts, 2);

    // A comes back: heartbeat and completion are refused.
    assert!(!queue::heartbeat(&mut conn, job.jobs_id, "worker-a", 30).unwrap());
    assert!(finalize_success(
        &mut conn,
        job.jobs_id,
        "worker-a",
        json!({ "output": "stale" })
    )
    .unwrap()
    .is_none());
    // B completes normally.
    let done = finalize_success(
        &mut conn,
        job.jobs_id,
        "worker-b",
        json!({ "output": "fresh" }),
    )
    .unwrap()
    .unwrap();
    assert_eq!(done.job_status, JobStatus::COMPLETED.code());
    assert_eq!(done.result.unwrap()["output"], "fresh");
}

#[test]
fn retries_back_off_then_dead_letter() {
    let Some(db) = TestDb::new() else { return };
    let mut conn = db.conn();
    let (job, _) = queue::enqueue(
        &mut conn,
        new_job(JobType::ASSISTANT_CHAT, None, json!({ "message": "hi" })),
    )
    .unwrap();
    for attempt in 1..=3 {
        diesel::update(jobs::table.find(job.jobs_id))
            .set(jobs::run_at.eq(chrono::Utc::now()))
            .execute(&mut conn)
            .unwrap();
        let c = queue::claim_next(&mut conn, "w", 30).unwrap().unwrap();
        assert_eq!(c.attempts, attempt);
        let after = queue::mark_failed(&mut conn, &c, "w", "upstream 503", true)
            .unwrap()
            .unwrap();
        if attempt < 3 {
            assert_eq!(after.job_status, JobStatus::PENDING.code());
            assert!(
                after.run_at > chrono::Utc::now(),
                "backoff pushes run_at into the future"
            );
            assert!(
                queue::claim_next(&mut conn, "w", 30).unwrap().is_none(),
                "not due yet"
            );
        } else {
            assert_eq!(after.job_status, JobStatus::DEAD.code());
            assert!(after.finished_at.is_some());
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn worker_runtime_processes_queue_and_drains_on_shutdown() {
    let Some(db) = TestDb::new() else { return };
    let ai = FakeAi::new();
    *ai.delay.lock().unwrap() = Some(Duration::from_millis(50));
    {
        let mut conn = db.conn();
        for i in 0..20 {
            queue::enqueue(
                &mut conn,
                new_job(
                    JobType::ASSISTANT_CHAT,
                    None,
                    json!({ "message": format!("m{i}") }),
                ),
            )
            .unwrap();
        }
    }
    let (tx, rx) = tokio::sync::watch::channel(false);
    let settings = WorkerSettings {
        worker_id: "rt".into(),
        concurrency: 4,
        poll_interval: Duration::from_millis(50),
        heartbeat_interval: Duration::from_millis(200),
        lease_seconds: 30,
        job_timeout: Duration::from_secs(5),
        drain_timeout: Duration::from_secs(10),
    };
    let executor = Arc::new(JobExecutorServiceImpl::new(ai.clone()));
    let service = WorkerServiceImpl::new(db.pool.clone(), executor, settings);
    let handle = tokio::spawn(async move { service.run_job_workers(rx).await });

    let pool = db.pool.clone();
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        let p = pool.clone();
        let done: i64 = tokio::task::spawn_blocking(move || {
            jobs::table
                .filter(jobs::job_status.eq(JobStatus::COMPLETED.code()))
                .count()
                .get_result(&mut p.get().unwrap())
                .unwrap()
        })
        .await
        .unwrap();
        if done == 20 {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "jobs not processed in time ({done}/20)"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    tx.send(true).unwrap();
    tokio::time::timeout(Duration::from_secs(15), handle)
        .await
        .expect("workers stop")
        .unwrap();
    assert_eq!(ai.calls(), 20, "each job executed once");
}

#[test]
fn two_schedulers_never_double_fire_and_reminder_notifies_members() {
    let Some(db) = TestDb::new() else { return };
    let mut conn = db.conn();
    // A user + farm + membership to receive the reminder.
    diesel::sql_query("INSERT INTO \"user\"(username,name,password) VALUES ('u1','U1','x')")
        .execute(&mut conn)
        .unwrap();
    diesel::sql_query("INSERT INTO farms(name, owner_user_id) VALUES ('F', 1)")
        .execute(&mut conn)
        .unwrap();
    diesel::sql_query(
        format!(
            "INSERT INTO farm_memberships(farm_id, user_id, farm_role) VALUES (1, 1, {})",
            FarmRole::FARM_OWNER.code()
        ),
    )
    .execute(&mut conn)
    .unwrap();
    let due = chrono::Utc::now() - chrono::Duration::minutes(1);
    diesel::sql_query(format!(
        "INSERT INTO schedules(schedules_id, name, farm_id, job_type, input, cron_expression, next_run_at, created_by)
         VALUES ('{}', 'Irrigate', 1, {}, '{{\"title\":\"Irrigate\"}}', '* * * * *', '{}', 1)",
        Uuid::new_v4(),
        JobType::REMINDER.code(),
        due.to_rfc3339()
    ))
    .execute(&mut conn)
    .unwrap();

    // Two "replicas" tick at the same instant, many times.
    let now = chrono::Utc::now();
    let handles: Vec<_> = (0..2)
        .map(|_| {
            let pool = db.pool.clone();
            std::thread::spawn(move || {
                let mut c = pool.get().unwrap();
                (0..5).map(|_| tick(&mut c, now).unwrap()).sum::<usize>()
            })
        })
        .collect();
    let fired: usize = handles.into_iter().map(|h| h.join().unwrap()).sum();
    assert_eq!(fired, 1, "exactly one job for the due occurrence");
    let runs: i64 = schedule_runs::table.count().get_result(&mut conn).unwrap();
    assert_eq!(runs, 1);
    let reminder_jobs: i64 = jobs::table
        .filter(jobs::job_type.eq(JobType::REMINDER.code()))
        .count()
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(reminder_jobs, 1);

    // Even bypassing the advisory lock, the (schedule_id, fire_time) key blocks a re-fire.
    diesel::sql_query(format!(
        "UPDATE schedules SET next_run_at = '{}'",
        due.to_rfc3339()
    ))
    .execute(&mut conn)
    .unwrap();
    assert_eq!(tick(&mut conn, now).unwrap(), 0);

    // Running the reminder job notifies the farm members.
    let job = queue::claim_next(&mut conn, "w", 30).unwrap().unwrap();
    finalize_success(&mut conn, job.jobs_id, "w", json!({}))
        .unwrap()
        .unwrap();
    let notes: i64 = notifications::table
        .filter(notifications::user_id.eq(1))
        .count()
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(notes, 1);
}

#[test]
fn retention_deletes_only_old_finished_jobs() {
    let Some(db) = TestDb::new() else { return };
    let mut conn = db.conn();
    let mut add = |status: &str, age_days: i64| {
        let (job, _) =
            queue::enqueue(&mut conn, new_job(JobType::ASSISTANT_CHAT, None, json!({}))).unwrap();
        let finished =
            (status != "PENDING").then(|| chrono::Utc::now() - chrono::Duration::days(age_days));
        diesel::update(jobs::table.filter(jobs::jobs_id.eq(job.jobs_id)))
            .set((
                jobs::job_status.eq(JobStatus::from_value(status).expect("known status").code()),
                jobs::finished_at.eq(finished),
            ))
            .execute(&mut conn)
            .unwrap();
        job.jobs_id
    };
    let old_done = add("COMPLETED", 100);
    let old_dead = add("DEAD", 100);
    let recent_done = add("COMPLETED", 5);
    let pending = add("PENDING", 0);

    let mut conn = db.conn();
    let deleted = queue::purge_finished(&mut conn, 90, 1_000).unwrap();
    assert_eq!(deleted, 2);
    let left: Vec<Uuid> = jobs::table.select(jobs::jobs_id).load(&mut conn).unwrap();
    assert!(!left.contains(&old_done) && !left.contains(&old_dead));
    assert!(left.contains(&recent_done) && left.contains(&pending));
}
