use std::process::ExitCode;
use std::time::Instant;

use actix_web::middleware::{from_fn, NormalizePath};
use actix_web::{web, App, HttpServer};
use tracing::{error, info};
use tracing_actix_web::TracingLogger;

use agriculture_api::config::AppConfig;
use agriculture_api::config::{APP_NAME, SHUTDOWN_TIMEOUT_SECONDS};
use agriculture_api::controllers::metrics_controller::count_responses;
use agriculture_api::controllers::{configure_app, AppStartTime};
use agriculture_api::utils::db::create_pool;
use agriculture_api::utils::run_migrations;
use std::sync::Arc;

use agriculture_api::services::jobs::{HttpAiClient, JobExecutor};
use agriculture_api::services::{
    AdminService, AuditService, AuthService, FarmService, HealthService, InsightService,
    InventoryService, JobService, NotificationService, ReferenceService, ScheduleService,
};
use agriculture_api::utils::security::{build_cors, security_headers};
use agriculture_api::utils::telemetry::{init_tracing, request_id_header};

#[actix_web::main]
async fn main() -> ExitCode {
    init_tracing();

    let config = match AppConfig::from_env() {
        Ok(c) => c,
        Err(e) => {
            error!(error = %e, "configuration error");
            return ExitCode::FAILURE;
        }
    };

    info!(
        app = APP_NAME,
        version = env!("CARGO_PKG_VERSION"),
        port = config.port,
        "starting"
    );

    // 1. Database pool (lazy: the server starts even if PostgreSQL is not up yet).
    let pool = create_pool(&config.database_url, config.db_pool_size);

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

    // 2. Services
    let executor = Arc::new(JobExecutor::new(Arc::new(HttpAiClient::new(
        &config.ai_service_url,
        config.ai_service_token.clone(),
    ))));
    let health_service = web::Data::new(HealthService::new(pool.clone()));
    let reference_service = web::Data::new(ReferenceService::new());
    let auth_service = web::Data::new(AuthService::new(pool.clone(), &config));
    let farm_service = web::Data::new(FarmService::new(pool.clone()));
    let inventory_service = web::Data::new(InventoryService::new(pool.clone()));
    let insight_service = web::Data::new(InsightService::new(pool.clone()));
    let job_service = web::Data::new(JobService::new(pool.clone(), executor, &config));
    let schedule_service = web::Data::new(ScheduleService::new(pool.clone()));
    let notification_service = web::Data::new(NotificationService::new(pool.clone()));
    let admin_service = web::Data::new(AdminService::new(pool.clone(), config.password_algorithm));
    let audit_service = web::Data::new(AuditService::new(pool.clone()));
    let pool_data = web::Data::new(pool.clone());
    let start_time = web::Data::new(AppStartTime(Instant::now()));
    let config_data = web::Data::new(config.clone());
    let origins = config.cors_allowed_origins.clone();

    // 3. HTTP server
    let server = HttpServer::new(move || {
        let cors = build_cors(&origins);

        // Last `.wrap()` is outermost: TracingLogger runs first and creates the request id,
        // which request_id_header then copies into the response.
        App::new()
            .wrap(from_fn(count_responses))
            .wrap(from_fn(request_id_header))
            .wrap(security_headers())
            .wrap(cors)
            .wrap(NormalizePath::trim())
            .wrap(TracingLogger::default())
            .app_data(config_data.clone())
            .app_data(health_service.clone())
            .app_data(reference_service.clone())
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
