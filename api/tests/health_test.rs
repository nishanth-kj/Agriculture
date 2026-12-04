use std::time::Instant;

use actix_web::{test, web, App};

use agriculture_api::controllers::{configure_app, AppStartTime};
use agriculture_api::services::{HealthServiceImpl, ReferenceServiceImpl};
use agriculture_api::utils::db::create_pool;
use agriculture_api::utils::security::{build_cors, security_headers};

/// Pool pointing at a port where nothing listens, so readiness must report 503
/// without the test needing a real PostgreSQL.
fn unreachable_pool() -> agriculture_api::utils::db::DbPool {
    create_pool("postgres://nobody:nothing@127.0.0.1:1/none", 1)
}

macro_rules! app {
    () => {
        test::init_service(
            App::new()
                .app_data(web::Data::new(HealthServiceImpl::new(unreachable_pool())))
                .app_data(web::Data::new(ReferenceServiceImpl::new()))
                .app_data(web::Data::new(AppStartTime(Instant::now())))
                .wrap(security_headers())
                .wrap(build_cors(&["http://localhost:3000".to_string()]))
                .configure(configure_app),
        )
        .await
    };
}

async fn get(uri: &str) -> (u16, String, serde_json::Value) {
    let app = app!();
    let resp = test::call_service(&app, test::TestRequest::get().uri(uri).to_request()).await;
    let status = resp.status().as_u16();
    let content_type = resp
        .headers()
        .get("content-type")
        .map(|v| v.to_str().unwrap_or_default().to_string())
        .unwrap_or_default();
    let body = test::read_body_json(resp).await;
    (status, content_type, body)
}

#[actix_rt::test]
async fn liveness_is_ok_without_database() {
    let (status, _, body) = get("/health/live").await;
    assert_eq!(status, 200);
    assert_eq!(body["status"], 1);
    assert!(body["error"].is_null());
    assert_eq!(body["data"]["status"], "ok");
}

#[actix_rt::test]
async fn readiness_reports_unavailable_database() {
    let (status, _, body) = get("/health/ready").await;
    assert_eq!(status, 503);
    assert_eq!(body["status"], 0);
    assert!(body["data"].is_null());
    assert_eq!(body["error"]["errorCode"], "SERVICE_UNAVAILABLE");
    assert_eq!(body["error"]["field"]["database"], "unavailable");
}

#[actix_rt::test]
async fn openapi_document_lists_paths() {
    let (status, _, body) = get("/api/v1/openapi.json").await;
    assert_eq!(status, 200);
    assert!(body["paths"]["/health/live"].is_object());
    assert!(body["paths"]["/health/ready"].is_object());
    assert!(body["paths"]["/api/v1/reference/crops"].is_object());
}

#[actix_rt::test]
async fn list_crops_paginates_and_filters() {
    let (status, _, body) = get("/api/v1/reference/crops?search=an&limit=2&offset=1").await;
    assert_eq!(status, 200);
    let page = &body["data"];
    assert_eq!(body["status"], 1);
    assert_eq!(page["limit"], 2);
    assert_eq!(page["offset"], 1);
    assert_eq!(page["items"].as_array().unwrap().len(), 2);
    assert!(page["total"].as_i64().unwrap() >= 3);
}

#[actix_rt::test]
async fn list_crops_rejects_invalid_limit_with_error_envelope() {
    let (status, content_type, body) = get("/api/v1/reference/crops?limit=500").await;
    assert_eq!(status, 400);
    assert_eq!(content_type, "application/json");
    assert_eq!(body["status"], 0);
    assert!(body["data"].is_null());
    assert_eq!(body["error"]["errorCode"], "VALIDATION_ERROR");
    assert_eq!(body["error"]["errorMessage"], "The request is not valid");
    assert!(body["error"]["field"]["detail"]
        .as_str()
        .unwrap()
        .contains("limit"));
}

#[actix_rt::test]
async fn malformed_query_type_is_error_envelope() {
    let (status, _, body) = get("/api/v1/reference/crops?limit=abc").await;
    assert_eq!(status, 400);
    assert_eq!(body["error"]["errorCode"], "VALIDATION_ERROR");
}

#[actix_rt::test]
async fn unknown_route_is_404_error_envelope() {
    let (status, _, body) = get("/api/v1/does-not-exist").await;
    assert_eq!(status, 404);
    assert_eq!(body["status"], 0);
    assert_eq!(body["error"]["errorCode"], "NOT_FOUND");
    assert_eq!(body["error"]["field"]["resource"], "route");
}

#[actix_rt::test]
async fn cors_and_security_headers_are_enforced() {
    let app = app!();

    let allowed = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/health/live")
            .insert_header(("Origin", "http://localhost:3000"))
            .to_request(),
    )
    .await;
    assert_eq!(allowed.status().as_u16(), 200);
    assert_eq!(
        allowed
            .headers()
            .get("access-control-allow-origin")
            .and_then(|v| v.to_str().ok()),
        Some("http://localhost:3000")
    );
    assert_eq!(
        allowed
            .headers()
            .get("x-content-type-options")
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        allowed
            .headers()
            .get("x-frame-options")
            .and_then(|v| v.to_str().ok()),
        Some("DENY")
    );
    assert_eq!(
        allowed
            .headers()
            .get("referrer-policy")
            .and_then(|v| v.to_str().ok()),
        Some("no-referrer")
    );
    assert!(allowed.headers().contains_key("permissions-policy"));

    let blocked = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/health/live")
            .insert_header(("Origin", "https://evil.example"))
            .to_request(),
    )
    .await;
    assert!(blocked
        .headers()
        .get("access-control-allow-origin")
        .is_none());
}
