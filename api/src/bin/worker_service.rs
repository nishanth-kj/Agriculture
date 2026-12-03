//! Background worker process (same image as the API, different command).
//!
//! Usage:
//!   worker-service                     run job workers, lease sweeper and scheduler
//!   worker-service migrate             apply pending migrations and exit
//!   worker-service create-admin USERNAME [EMAIL]
//!                                      create (or promote) a platform admin; the password
//!                                      is read from the ADMIN_PASSWORD environment variable
//!
//! On SIGINT/SIGTERM the loops stop claiming new work and in-flight jobs get up to
//! 30 s to finish; anything still running is recovered by lease expiry.

use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use diesel::prelude::*;
use tokio::sync::watch;
use tracing::{error, info};

use agriculture_api::config::AppConfig;
use agriculture_api::config::{SHUTDOWN_TIMEOUT_SECONDS, STALE_LEASE_RECOVERY_INTERVAL_MS};
use agriculture_api::constants::{GlobalRole, Status};
use agriculture_api::exceptions::AppException;
use agriculture_api::models::database::{role, user, user_role};
use agriculture_api::models::database::{NewAudit, NewUser, NewUserRole};
use agriculture_api::services::audit_service;
use agriculture_api::services::auth_service::{find_by_identifier, insert_user_with_role};
use agriculture_api::services::jobs::{HttpAiClient, JobExecutor};
use agriculture_api::services::workers::{
    run_job_workers, run_scheduler, run_sweeper, WorkerSettings,
};
use agriculture_api::utils::db::{self, create_pool, DbPool};
use agriculture_api::utils::run_migrations;
use agriculture_api::utils::validate::validate_password;
use agriculture_api::utils::{password::hash_password, validate, EnvReader};

#[tokio::main]
async fn main() -> ExitCode {
    agriculture_api::utils::telemetry::init_tracing();

    let config = match AppConfig::from_env() {
        Ok(c) => c,
        Err(e) => {
            error!(error = %e, "configuration error");
            return ExitCode::FAILURE;
        }
    };
    let pool = create_pool(&config.database_url, config.db_pool_size);
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("migrate") => migrate(pool).await,
        Some("create-admin") => create_admin(pool, &config, &args[1..]).await,
        Some(other) => {
            error!(
                command = other,
                "unknown command (expected: migrate, create-admin)"
            );
            ExitCode::FAILURE
        }
        None => run(pool, config).await,
    }
}

async fn migrate(pool: DbPool) -> ExitCode {
    match tokio::task::spawn_blocking(move || run_migrations(&pool).map_err(|e| e.to_string()))
        .await
    {
        Ok(Ok(n)) => {
            info!(applied = n, "database migrations applied");
            ExitCode::SUCCESS
        }
        Ok(Err(e)) => {
            error!(error = %e, "failed to apply migrations");
            ExitCode::FAILURE
        }
        Err(e) => {
            error!(error = %e, "migration task failed");
            ExitCode::FAILURE
        }
    }
}

async fn create_admin(pool: DbPool, config: &AppConfig, args: &[String]) -> ExitCode {
    let result: Result<i32, AppException> = async {
        let username = validate::username(args.first().map(String::as_str).unwrap_or_default())?;
        let email = args.get(1).map(|e| validate::email(e)).transpose()?;
        let password = EnvReader::process()
            .optional("ADMIN_PASSWORD")
            .ok_or_else(|| {
                AppException::BadRequest("set ADMIN_PASSWORD in the environment".into())
            })?;
        validate_password(&password)?;
        let hash = hash_password(&password, config.password_algorithm)?;
        db::run(&pool, move |conn| {
            conn.transaction(|conn| {
                let id = match find_by_identifier(conn, &username)? {
                    Some(existing) => {
                        diesel::update(user::table.find(existing.id))
                            .set((
                                user::password.eq(&hash),
                                user::status.eq(Status::Active.code()),
                            ))
                            .execute(conn)?;
                        existing.id
                    }
                    None => insert_user_with_role(
                        conn,
                        NewUser {
                            username: &username,
                            email: email.as_deref(),
                            name: &username,
                            password: &hash,
                            parent_user_id: None,
                            status: Status::Active.code(),
                            created_by: None,
                        },
                        GlobalRole::Admin,
                        None,
                    )?,
                };
                let admin_role: i32 = role::table
                    .filter(role::name.eq(GlobalRole::Admin.as_str()))
                    .select(role::id)
                    .first(conn)?;
                diesel::insert_into(user_role::table)
                    .values(NewUserRole {
                        user_id: id,
                        role_id: admin_role,
                        status: Status::Active.code(),
                        created_by: None,
                    })
                    .on_conflict_do_nothing()
                    .execute(conn)?;
                audit_service::record(
                    conn,
                    NewAudit::new(None, "admin.bootstrap", "user").entity(id),
                )?;
                Ok(id)
            })
        })
        .await
    }
    .await;
    match result {
        Ok(id) => {
            info!(user_id = id, "admin account ready");
            ExitCode::SUCCESS
        }
        Err(e) => {
            error!(error = %e, "create-admin failed");
            ExitCode::FAILURE
        }
    }
}

async fn run(pool: DbPool, config: AppConfig) -> ExitCode {
    let executor = Arc::new(JobExecutor::new(Arc::new(HttpAiClient::new(
        &config.ai_service_url,
        config.ai_service_token.clone(),
    ))));
    let settings = WorkerSettings {
        worker_id: config.worker_id.clone(),
        concurrency: config.worker_concurrency.max(1),
        poll_interval: Duration::from_millis(config.poll_interval_ms),
        heartbeat_interval: Duration::from_millis(config.heartbeat_interval_ms),
        lease_seconds: config.lease_duration_seconds,
        job_timeout: Duration::from_millis(config.ai_request_timeout_ms),
        drain_timeout: Duration::from_secs(SHUTDOWN_TIMEOUT_SECONDS),
    };
    info!(
        worker_id = %settings.worker_id,
        concurrency = settings.concurrency,
        scheduler = config.scheduler_enabled,
        "worker-service starting"
    );

    let (tx, rx) = watch::channel(false);
    let mut tasks = vec![
        tokio::spawn(run_job_workers(
            pool.clone(),
            executor,
            settings,
            rx.clone(),
        )),
        tokio::spawn(run_sweeper(
            pool.clone(),
            Duration::from_millis(STALE_LEASE_RECOVERY_INTERVAL_MS),
            rx.clone(),
        )),
    ];
    if config.scheduler_enabled {
        tasks.push(tokio::spawn(run_scheduler(
            pool.clone(),
            Duration::from_millis(config.scheduler_tick_ms),
            rx.clone(),
        )));
    }

    if let Err(e) = shutdown_signal().await {
        error!(error = %e, "failed to listen for shutdown signal");
    }
    info!("shutdown signal received; draining");
    let _ = tx.send(true);
    for t in tasks {
        let _ = t.await;
    }
    info!("worker-service stopped");
    ExitCode::SUCCESS
}

async fn shutdown_signal() -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut term = signal(SignalKind::terminate())?;
        tokio::select! {
            r = tokio::signal::ctrl_c() => r,
            _ = term.recv() => Ok(()),
        }
    }
    #[cfg(not(unix))]
    {
        tokio::signal::ctrl_c().await
    }
}
