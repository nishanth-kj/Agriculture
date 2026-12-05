//! Agriculture API: one binary, several commands (same image for every role).
//!
//! Usage:
//!   agriculture-api                    run the HTTP API (same as `serve`)
//!   agriculture-api serve              run the HTTP API
//!   agriculture-api worker             run job workers, lease sweeper and scheduler
//!   agriculture-api migrate            apply pending migrations and exit
//!   agriculture-api create-admin USERNAME [EMAIL]
//!                                      create (or promote) a platform admin; the password
//!                                      is read from the ADMIN_PASSWORD environment variable
//!
//! On SIGINT/SIGTERM the API gives in-flight requests 30 s to finish; the worker stops
//! claiming new work and in-flight jobs get up to 30 s, the rest is recovered by lease expiry.

use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use actix_web::middleware::{from_fn, NormalizePath};
use actix_web::{web, App, HttpServer};
use tokio::sync::watch;
use tracing::{error, info, warn};
use tracing_actix_web::TracingLogger;

use agriculture_api::config::{
    AppConfig, WorkerSettings, APP_NAME, SHUTDOWN_TIMEOUT_SECONDS, STALE_LEASE_RECOVERY_INTERVAL_MS,
};
use agriculture_api::controllers::metrics_controller::count_responses;
use agriculture_api::controllers::{configure_app, AppStartTime};
use agriculture_api::services::admin_service::AdminServiceTrait;
use agriculture_api::services::worker_service::WorkerServiceTrait;
use agriculture_api::services::SeedServiceTrait;
use agriculture_api::services::{
    AdminServiceImpl, AiServiceImpl, AuditServiceImpl, AuthServiceImpl, FarmServiceImpl,
    HealthServiceImpl, InsightServiceImpl, InventoryServiceImpl, JobExecutorServiceImpl,
    JobServiceImpl, MarketPriceServiceImpl, NotificationServiceImpl, ReferenceServiceImpl,
    ScheduleServiceImpl, SeedServiceImpl, WorkerServiceImpl,
};
use agriculture_api::utils::db::{create_pool, DbPool};
use agriculture_api::utils::run_migrations;
use agriculture_api::utils::security::{build_cors, security_headers};
use agriculture_api::utils::telemetry::{init_tracing, log_requests};
use agriculture_api::utils::EnvReader;

fn main() -> ExitCode {
    // Container healthcheck: needs no configuration or database, only the local port.
    if std::env::args().nth(1).as_deref() == Some("healthcheck") {
        return healthcheck();
    }

    init_tracing();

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
        None | Some("serve") => actix_web::rt::System::new().block_on(serve(pool, config)),
        Some("worker") => tokio_runtime().block_on(worker(pool, config)),
        Some("migrate") => migrate(&pool),
        Some("create-admin") => tokio_runtime().block_on(create_admin(pool, config, &args[1..])),
        Some("seed") => tokio_runtime().block_on(seed(pool, config)),
        Some(other) => {
            error!(
                command = other,
                "unknown command (expected: serve, worker, migrate, seed, create-admin, healthcheck)"
            );
            ExitCode::FAILURE
        }
    }
}

/// Exits 0 when `GET /health/live` on this container answers 200 (used by Docker, so the
/// runtime image needs no curl).
fn healthcheck() -> ExitCode {
    let port = std::env::var("PORT").unwrap_or_else(|_| agriculture_api::config::PORT.to_string());
    let url = format!("http://127.0.0.1:{port}/health/live");
    let ok = tokio_runtime().block_on(async {
        reqwest::Client::new()
            .get(&url)
            .timeout(std::time::Duration::from_secs(3))
            .send()
            .await
            .is_ok_and(|r| r.status().is_success())
    });
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn tokio_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime")
}

fn migrate(pool: &DbPool) -> ExitCode {
    match run_migrations(pool) {
        Ok(n) => {
            info!(applied = n, "database migrations applied");
            ExitCode::SUCCESS
        }
        Err(e) => {
            error!(error = %e, "failed to apply migrations");
            ExitCode::FAILURE
        }
    }
}

async fn serve(pool: DbPool, config: AppConfig) -> ExitCode {
    info!(
        app = APP_NAME,
        version = env!("CARGO_PKG_VERSION"),
        port = config.port,
        "starting"
    );

    // 1. Migrations (the pool is lazy: the server starts even if PostgreSQL is not up yet).
    if config.run_migrations {
        let pool = pool.clone();
        match web::block(move || run_migrations(&pool).map_err(|e| e.to_string())).await {
            Ok(Ok(n)) => info!(applied = n, "database migrations applied"),
            Ok(Err(e)) => {
                error!(error = %e, "failed to apply migrations");
                return ExitCode::FAILURE;
            }
            Err(e) => {
                error!(error = %e, "migration task failed");
                return ExitCode::FAILURE;
            }
        }
    }

    // Demo data (SEED=true; local development only, so it also needs DEBUG=true).
    if config.seed && !config.debug {
        warn!("SEED=true ignored: demo data is only created when DEBUG=true");
    } else if config.seed {
        if let Err(e) = SeedServiceImpl::new(pool.clone(), config.clone())
            .run()
            .await
        {
            error!(error = %e, "seeding failed");
            return ExitCode::FAILURE;
        }
    }

    // 2. Services
    let executor = Arc::new(JobExecutorServiceImpl::new(Arc::new(AiServiceImpl::new(
        &config.ai_service_url,
        config.ai_service_token.clone(),
    ))));
    let health_service = web::Data::new(HealthServiceImpl::new(pool.clone()));
    let reference_service = web::Data::new(ReferenceServiceImpl::new());
    let market_price_service =
        web::Data::new(MarketPriceServiceImpl::new(config.data_gov_api_key.clone()));
    let auth_service = web::Data::new(AuthServiceImpl::new(pool.clone(), &config));
    let farm_service = web::Data::new(FarmServiceImpl::new(pool.clone()));
    let inventory_service = web::Data::new(InventoryServiceImpl::new(pool.clone()));
    let insight_service = web::Data::new(InsightServiceImpl::new(pool.clone()));
    let job_service = web::Data::new(JobServiceImpl::new(pool.clone(), executor, &config));
    let schedule_service = web::Data::new(ScheduleServiceImpl::new(pool.clone()));
    let notification_service = web::Data::new(NotificationServiceImpl::new(pool.clone()));
    let admin_service = web::Data::new(AdminServiceImpl::new(
        pool.clone(),
        config.password_algorithm,
    ));
    let audit_service = web::Data::new(AuditServiceImpl::new(pool.clone()));
    let pool_data = web::Data::new(pool.clone());
    let start_time = web::Data::new(AppStartTime(Instant::now()));
    let config_data = web::Data::new(config.clone());
    let origins = config.cors_allowed_origins.clone();

    // 3. HTTP server
    let server = HttpServer::new(move || {
        let cors = build_cors(&origins);

        // Last `.wrap()` is outermost: TracingLogger runs first and creates the request id,
        // which log_requests then logs and copies into the response.
        App::new()
            .wrap(from_fn(count_responses))
            .wrap(from_fn(log_requests))
            .wrap(security_headers())
            .wrap(cors)
            .wrap(NormalizePath::trim())
            .wrap(TracingLogger::default())
            .app_data(config_data.clone())
            .app_data(health_service.clone())
            .app_data(reference_service.clone())
            .app_data(market_price_service.clone())
            .app_data(auth_service.clone())
            .app_data(farm_service.clone())
            .app_data(inventory_service.clone())
            .app_data(insight_service.clone())
            .app_data(job_service.clone())
            .app_data(schedule_service.clone())
            .app_data(notification_service.clone())
            .app_data(admin_service.clone())
            .app_data(audit_service.clone())
            .app_data(pool_data.clone())
            .app_data(start_time.clone())
            .configure(configure_app)
    })
    // In-flight requests get this long to finish after SIGINT/SIGTERM.
    .shutdown_timeout(SHUTDOWN_TIMEOUT_SECONDS)
    .bind(("0.0.0.0", config.port));

    let server = match server {
        Ok(s) => s,
        Err(e) => {
            error!(port = config.port, error = %e, "failed to bind");
            return ExitCode::FAILURE;
        }
    };

    match server.run().await {
        Ok(()) => {
            info!("shut down gracefully");
            ExitCode::SUCCESS
        }
        Err(e) => {
            error!(error = %e, "server error");
            ExitCode::FAILURE
        }
    }
}

async fn worker(pool: DbPool, config: AppConfig) -> ExitCode {
    let executor = Arc::new(JobExecutorServiceImpl::new(Arc::new(AiServiceImpl::new(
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
        "worker starting"
    );
    let service = Arc::new(WorkerServiceImpl::new(pool, executor, settings));

    let (tx, rx) = watch::channel(false);
    let mut tasks = vec![
        tokio::spawn({
            let (service, rx) = (service.clone(), rx.clone());
            async move { service.run_job_workers(rx).await }
        }),
        tokio::spawn({
            let (service, rx) = (service.clone(), rx.clone());
            let interval = Duration::from_millis(STALE_LEASE_RECOVERY_INTERVAL_MS);
            async move { service.run_sweeper(interval, rx).await }
        }),
    ];
    if config.scheduler_enabled {
        tasks.push(tokio::spawn({
            let (service, rx) = (service.clone(), rx.clone());
            let interval = Duration::from_millis(config.scheduler_tick_ms);
            async move { service.run_scheduler(interval, rx).await }
        }));
    }

    if let Err(e) = shutdown_signal().await {
        error!(error = %e, "failed to listen for shutdown signal");
    }
    info!("shutdown signal received; draining");
    let _ = tx.send(true);
    for t in tasks {
        let _ = t.await;
    }
    info!("worker stopped");
    ExitCode::SUCCESS
}

/// `agriculture-api seed`: applies migrations, then creates the SEED_* demo data.
async fn seed(pool: DbPool, config: AppConfig) -> ExitCode {
    if !config.debug {
        error!("seed refused: demo data is only created when DEBUG=true");
        return ExitCode::FAILURE;
    }
    if migrate(&pool) != ExitCode::SUCCESS {
        return ExitCode::FAILURE;
    }
    match SeedServiceImpl::new(pool, config).run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            error!(error = %e, "seeding failed");
            ExitCode::FAILURE
        }
    }
}

async fn create_admin(pool: DbPool, config: AppConfig, args: &[String]) -> ExitCode {
    let Some(password) = EnvReader::process().optional("ADMIN_PASSWORD") else {
        error!("set ADMIN_PASSWORD in the environment");
        return ExitCode::FAILURE;
    };
    let username = args.first().map(String::as_str).unwrap_or_default();
    let email = args.get(1).map(String::as_str);
    let service = AdminServiceImpl::new(pool, config.password_algorithm);
    match service.bootstrap_admin(username, email, &password).await {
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
