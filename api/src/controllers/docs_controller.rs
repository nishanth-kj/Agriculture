use actix_web::{web, HttpResponse};
use utoipa::OpenApi;

use crate::controllers::{health_controller, reference_controller};
use crate::models::dtos::{CropDto, LivenessDto, ReadinessDto};
use crate::utils::ProblemDetails;

/// OpenAPI document generated from handler annotations, so the spec cannot drift
/// from the code (Post-Board hand-writes its JSON; this derives it).
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Agriculture API",
        description = "Public REST API for the Agriculture platform. Errors use RFC 9457 problem+json."
    ),
    paths(
        health_controller::live,
        health_controller::ready,
        reference_controller::list_crops
    ),
    components(schemas(LivenessDto, ReadinessDto, ProblemDetails, CropDto)),
    tags(
        (name = "Health", description = "Liveness and readiness probes"),
        (name = "Reference", description = "Read-only reference data for client forms")
    )
)]
pub struct ApiDoc;

pub async fn openapi_json() -> HttpResponse {
    HttpResponse::Ok().json(ApiDoc::openapi())
}

pub async fn swagger_ui() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(SWAGGER_HTML)
}

const SWAGGER_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Agriculture API Documentation</title>
  <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5.11.0/swagger-ui.css" />
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@5.11.0/swagger-ui-bundle.js"></script>
  <script>
    window.onload = function () {
      window.ui = SwaggerUIBundle({ url: "/api/v1/openapi.json", dom_id: "#swagger-ui", deepLinking: true });
    };
  </script>
</body>
</html>"##;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/openapi.json", web::get().to(openapi_json))
        .route("/docs", web::get().to(swagger_ui));
}
