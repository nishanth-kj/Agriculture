pub mod docs_controller;
pub mod health_controller;

use actix_web::web;

pub use docs_controller::configure as configure_docs;
pub use health_controller::configure as configure_health;
pub use health_controller::AppStartTime;

use crate::constants::API_VERSION_PREFIX;

/// Registers every route. Shared by `main` and integration tests so they cannot drift.
///
/// Operational endpoints (`/health/*`) live at the root for load balancers and
/// orchestrators; versioned resources go under `/v1`.
pub fn configure_app(cfg: &mut web::ServiceConfig) {
    cfg.configure(configure_health)
        .service(web::scope(API_VERSION_PREFIX).configure(configure_docs));
}
