//! Dedicated background worker process (same image as the API, different command).
//!
//! Usage:
//!   worker-service            run workers until SIGINT/SIGTERM
//!   worker-service migrate    apply pending migrations and exit
//!
//! The PostgreSQL queue workers, lease sweeper and scheduler are registered here in
//! phases P6/P7 (ADR-0005, ADR-0006).

use std::process::ExitCode;

use log::{error, info};

use agriculture_api::config::AppConfig;
use agriculture_api::db::{create_pool, run_migrations};

#[tokio::main]
async fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let config = match AppConfig::from_env() {
        Ok(c) => c,
        Err(e) => {
            error!("configuration error: {e}");
            return ExitCode::FAILURE;
        }
    };

    let pool = create_pool(&config.database_url, config.db_pool_size);

    if std::env::args().nth(1).as_deref() == Some("migrate") {
        let result =
            tokio::task::spawn_blocking(move || run_migrations(&pool).map_err(|e| e.to_string()))
                .await;
        return match result {
            Ok(Ok(n)) => {
                info!("Database migrations applied: {n}");
                ExitCode::SUCCESS
            }
            Ok(Err(e)) => {
                error!("failed to apply migrations: {e}");
                ExitCode::FAILURE
            }
            Err(e) => {
                error!("migration task failed: {e}");
                ExitCode::FAILURE
            }
        };
    }

    info!(
        "Worker {} started (concurrency {}, poll {} ms). No job queues registered yet.",
        config.worker_id, config.worker_concurrency, config.poll_interval_ms
    );

    if let Err(e) = shutdown_signal().await {
        error!("failed to listen for shutdown signal: {e}");
        return ExitCode::FAILURE;
    }
    info!("Shutdown signal received, worker stopping.");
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
