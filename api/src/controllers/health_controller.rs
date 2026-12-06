use crate::services::HealthServiceTrait;
use actix_web::http::StatusCode;
use std::time::Instant;

use crate::constants::ErrorStatus;
use crate::models::{ApiErrorDetail, ApiErrorResponse, ApiResponse};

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
    responses((status = 200, description = "Process is alive", body = ApiResponse<LivenessDto>))
)]
pub async fn live(start: web::Data<AppStartTime>) -> HttpResponse {
    ApiResponse::success(LivenessDto {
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
        (status = 200, description = "Ready to serve traffic", body = ApiResponse<ReadinessDto>),
        (status = 503, description = "A required dependency is unavailable; `field` holds the readiness check", body = ApiErrorResponse)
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
        ApiResponse::success(body)
    } else {
        ApiResponse::failure(
            StatusCode::SERVICE_UNAVAILABLE,
            ApiErrorDetail {
                error_code: ErrorStatus::SERVICE_UNAVAILABLE.value().to_string(),
                error_message: "The service is temporarily unavailable".to_string(),
                field: serde_json::to_value(&body).ok(),
            },
        )
    }
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/health")
            .route("/live", web::get().to(live))
            .route("/ready", web::get().to(ready)),
    );
}
