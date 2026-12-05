pub mod admin_controller;
pub mod auth_controller;
pub mod docs_controller;
pub mod farm_controller;
pub mod health_controller;
pub mod job_controller;
pub mod metrics_controller;
pub mod reference_controller;

use actix_web::{error, web, HttpRequest};

pub use docs_controller::configure as configure_docs;
pub use health_controller::configure as configure_health;
pub use health_controller::AppStartTime;
pub use reference_controller::configure as configure_reference;

use crate::config::API_VERSION_PREFIX;
use crate::exceptions::AppException;

/// Registers every route. Shared by `main` and integration tests so they cannot drift.
///
/// Operational endpoints (`/health/*`, `/metrics`) live at the root for load balancers,
/// orchestrators and scrapers; versioned resources go under `/api/v1`.
pub fn configure_app(cfg: &mut web::ServiceConfig) {
    cfg.app_data(web::QueryConfig::default().error_handler(query_error))
        .app_data(
            web::JsonConfig::default()
                .limit(256 * 1024)
                .error_handler(json_error),
        )
        .app_data(web::PathConfig::default().error_handler(path_error))
        .configure(docs_controller::configure_root)
        .configure(configure_health)
        .configure(metrics_controller::configure)
        .service(
            web::scope(API_VERSION_PREFIX)
                .configure(configure_docs)
                .configure(configure_reference)
                .configure(auth_controller::configure)
                .configure(farm_controller::configure)
                .configure(job_controller::configure)
                .configure(admin_controller::configure),
        )
        .default_service(web::to(not_found));
}

// Extractor failures are rendered as the API error envelope instead of Actix's plain-text default.
fn query_error(err: error::QueryPayloadError, _: &HttpRequest) -> error::Error {
    AppException::BadRequest(format!("invalid query string: {err}")).into()
}

fn json_error(err: error::JsonPayloadError, _: &HttpRequest) -> error::Error {
    AppException::BadRequest(format!("invalid JSON body: {err}")).into()
}

fn path_error(err: error::PathError, _: &HttpRequest) -> error::Error {
    AppException::BadRequest(format!("invalid path parameter: {err}")).into()
}

async fn not_found() -> Result<actix_web::HttpResponse, AppException> {
    Err(AppException::NotFound("route"))
}
