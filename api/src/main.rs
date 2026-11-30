use std::process::ExitCode;
use std::time::Instant;

use actix_cors::Cors;
use actix_web::{http, middleware, web, App, HttpServer};
use log::{error, info};

use agriculture_api::config::AppConfig;
use agriculture_api::constants::APP_NAME;
use agriculture_api::controllers::{configure_app, AppStartTime};
use agriculture_api::db::{create_pool, run_migrations};
use agriculture_api::services::HealthService;

#[actix_web::main]
async fn main() -> ExitCode {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let config = match AppConfig::from_env() {
        Ok(c) => c,
        Err(e) => {
            error!("configuration error: {e}");
            return ExitCode::FAILURE;
        }
    };

    info!(
        "Starting {APP_NAME} v{} on 0.0.0.0:{}",
        env!("CARGO_PKG_VERSION"),
        config.port
    );

    // 1. Database pool (lazy: the server starts even if PostgreSQL is not up yet).
    let pool = create_pool(&config.database_url, config.db_pool_size);

    if config.run_migrations {
        let pool = pool.clone();
        match web::block(move || run_migrations(&pool).map_err(|e| e.to_string())).await {
            Ok(Ok(n)) => info!("Database migrations applied: {n}"),
            Ok(Err(e)) => {
                error!("failed to apply migrations: {e}");
                return ExitCode::FAILURE;
            }
            Err(e) => {
                error!("migration task failed: {e}");
                return ExitCode::FAILURE;
            }
        }
    }

    // 2. Services
    let health_service = web::Data::new(HealthService::new(pool.clone()));
    let start_time = web::Data::new(AppStartTime(Instant::now()));
    let config_data = web::Data::new(config.clone());
    let origins = config.cors_allowed_origins.clone();

    // 3. HTTP server
    let server = HttpServer::new(move || {
        let cors = origins
            .iter()
            .fold(Cors::default(), |cors, origin| cors.allowed_origin(origin))
            .allowed_methods(vec!["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"])
            .allowed_headers(vec![
                http::header::AUTHORIZATION,
                http::header::ACCEPT,
                http::header::CONTENT_TYPE,
                http::header::HeaderName::from_static("idempotency-key"),
                http::header::HeaderName::from_static("x-farm-id"),
            ])
            .supports_credentials()
            .max_age(3600);

        App::new()
            .wrap(cors)
            .wrap(middleware::Logger::default())
            .wrap(middleware::NormalizePath::trim())
            .app_data(config_data.clone())
            .app_data(health_service.clone())
            .app_data(start_time.clone())
            .configure(configure_app)
    })
    .bind(("0.0.0.0", config.port));

    let server = match server {
        Ok(s) => s,
        Err(e) => {
            error!("failed to bind port {}: {e}", config.port);
            return ExitCode::FAILURE;
        }
    };

    match server.run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            error!("server error: {e}");
            ExitCode::FAILURE
        }
    }
}
