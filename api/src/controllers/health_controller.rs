use crate::services::HealthServiceTrait;
use std::time::Instant;

use actix_web::{web, HttpResponse};
use chrono::Utc;

use crate::models::{LivenessDto, ReadinessDto};
use crate::services::HealthServiceImpl;

pub struct AppStartTime(pub Instant);

/// Liveness: the process is up. Never touches dependencies.
#[utoipa::path(
    get,
    path = "/health/live",
    tag = "Health",
    responses((status = 200, description = "Process is alive", body = LivenessDto))
)]
pub async fn live(start: web::Data<AppStartTime>) -> HttpResponse {
    HttpResponse::Ok().json(LivenessDto {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
        uptime_seconds: start.0.elapsed().as_secs(),
    })
}

/// Readiness: required dependencies (PostgreSQL) are reachable.
#[utoipa::path(
    get,
    path = "/health/ready",
    tag = "Health",
    responses(
        (status = 200, description = "Ready to serve traffic", body = ReadinessDto),
        (status = 503, description = "A required dependency is unavailable", body = ReadinessDto)
    )
)]
pub async fn ready(service: web::Data<HealthServiceImpl>) -> HttpResponse {
    let svc = service.get_ref().clone();
    let db_ok = matches!(web::block(move || svc.ping_database()).await, Ok(Ok(())));

    let body = ReadinessDto {
        status: if db_ok { "ok" } else { "unavailable" },
        database: if db_ok { "ok" } else { "unavailable" },
        timestamp: Utc::now().to_rfc3339(),
    };

    if db_ok {
        HttpResponse::Ok().json(body)
    } else {
        HttpResponse::ServiceUnavailable().json(body)
    }
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/health")
            .route("/live", web::get().to(live))
            .route("/ready", web::get().to(ready)),
    );
}
