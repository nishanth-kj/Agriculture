use actix_web::body::MessageBody;
use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::http::header;
use actix_web::middleware::Next;
use actix_web::{web, HttpRequest, HttpResponse};

use crate::config::AppConfig;
use crate::exceptions::AppException;
use crate::services::metrics;
use crate::utils::db::{self, DbPool};

/// Prometheus scrape endpoint. When `METRICS_TOKEN` is set, requires
/// `Authorization: Bearer <METRICS_TOKEN>`.
pub async fn metrics_endpoint(
    req: HttpRequest,
    pool: Option<web::Data<DbPool>>,
    config: Option<web::Data<AppConfig>>,
) -> Result<HttpResponse, AppException> {
    if let Some(expected) = config.as_ref().and_then(|c| c.metrics_token.as_ref()) {
        let given = req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .unwrap_or_default();
        use subtle::ConstantTimeEq;
        if given
            .as_bytes()
            .ct_eq(expected.expose().as_bytes())
            .unwrap_u8()
            != 1
        {
            return Err(AppException::Unauthorized);
        }
    }
    let snapshot = match pool {
        Some(p) => db::run(&p, metrics::queue_snapshot).await.ok(),
        None => None,
    };
    Ok(HttpResponse::Ok()
        .content_type("text/plain; version=0.0.4")
        .body(metrics::render(snapshot.as_ref())))
}

/// Middleware counting responses by status class.
pub async fn count_responses(
    req: ServiceRequest,
    next: Next<impl MessageBody>,
) -> Result<ServiceResponse<impl MessageBody>, actix_web::Error> {
    let res = next.call(req).await?;
    metrics::record_status(res.status().as_u16());
    Ok(res)
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/metrics", web::get().to(metrics_endpoint));
}
