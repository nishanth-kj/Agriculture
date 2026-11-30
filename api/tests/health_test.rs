use std::time::Instant;

use actix_web::{test, web, App};

use agriculture_api::controllers::{configure_app, AppStartTime};
use agriculture_api::db::create_pool;
use agriculture_api::services::HealthService;

/// Pool pointing at a port where nothing listens, so readiness must report 503
/// without the test needing a real PostgreSQL.
fn unreachable_pool() -> agriculture_api::db::DbPool {
    create_pool("postgres://nobody:nothing@127.0.0.1:1/none", 1)
}

macro_rules! app {
    () => {
        test::init_service(
            App::new()
                .app_data(web::Data::new(HealthService::new(unreachable_pool())))
                .app_data(web::Data::new(AppStartTime(Instant::now())))
                .configure(configure_app),
        )
        .await
    };
}

#[actix_rt::test]
async fn liveness_is_ok_without_database() {
    let app = app!();
    let resp = test::call_service(
        &app,
        test::TestRequest::get().uri("/health/live").to_request(),
    )
    .await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["status"], "ok");
}

#[actix_rt::test]
async fn readiness_reports_unavailable_database() {
    let app = app!();
    let resp = test::call_service(
        &app,
        test::TestRequest::get().uri("/health/ready").to_request(),
    )
    .await;
    assert_eq!(resp.status(), 503);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["database"], "unavailable");
}

#[actix_rt::test]
async fn openapi_document_lists_health_paths() {
    let app = app!();
    let resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/v1/openapi.json")
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["paths"]["/health/live"].is_object());
    assert!(body["paths"]["/health/ready"].is_object());
}
