use actix_web::{web, HttpResponse};
use utoipa::OpenApi;

use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::Modify;

use crate::constants::FarmRole;
use crate::controllers::{
    admin_controller, auth_controller, farm_controller, health_controller, job_controller,
    reference_controller,
};
use crate::models::dtos::*;
use crate::utils::ProblemDetails;

struct BearerAuth;

impl Modify for BearerAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .description(Some("Token from `/api/v1/auth/login`. Browsers may rely on the HttpOnly `token` cookie instead."))
                    .build(),
            ),
        );
    }
}

/// OpenAPI document generated from handler annotations, so the spec cannot drift
/// from the code (Post-Board hand-writes its JSON; this derives it).
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Agriculture API",
        description = "Public REST API for the Agriculture platform. Errors use RFC 9457 problem+json."
    ),
    modifiers(&BearerAuth),
    paths(
        health_controller::live,
        health_controller::ready,
        reference_controller::list_crops,
        auth_controller::register,
        auth_controller::login,
        auth_controller::logout,
        auth_controller::me,
        auth_controller::update_me,
        auth_controller::change_password,
        auth_controller::notifications,
        auth_controller::read_notification,
        farm_controller::list_farms,
        farm_controller::create_farm,
        farm_controller::get_farm,
        farm_controller::update_farm,
        farm_controller::archive_farm,
        farm_controller::farm_dashboard,
        farm_controller::list_members,
        farm_controller::add_member,
        farm_controller::remove_member,
        farm_controller::list_inventory,
        farm_controller::create_inventory,
        farm_controller::update_inventory,
        farm_controller::delete_inventory,
        farm_controller::list_soil_tests,
        farm_controller::get_soil_test,
        farm_controller::list_crop_predictions,
        farm_controller::list_schedules,
        farm_controller::create_schedule,
        farm_controller::update_schedule,
        farm_controller::delete_schedule,
        job_controller::create_job,
        job_controller::list_jobs,
        job_controller::job_types,
        job_controller::get_job,
        job_controller::cancel_job,
        admin_controller::list_workers,
        admin_controller::create_worker,
        admin_controller::delete_worker,
        admin_controller::dashboard,
        admin_controller::audit_logs
    ),
    components(schemas(
        LivenessDto, ReadinessDto, ProblemDetails, CropDto, FarmRole,
        RegisterRequest, LoginRequest, ChangePasswordRequest, UpdateProfileRequest, AuthResponse,
        MeDto, FarmMembershipSummary, FarmDto, CreateFarmRequest, UpdateFarmRequest, MemberDto,
        AddMemberRequest, FarmDashboardDto, InventoryItemDto, CreateInventoryRequest,
        UpdateInventoryRequest, SoilParameters, SoilTestDto, CropPredictionDto, JobDto,
        CreateJobRequest, JobTypeDto, ScheduleDto, CreateScheduleRequest, UpdateScheduleRequest,
        NotificationDto, AdminWorkerDto, UserSummaryDto, CreateWorkerRequest, AdminDashboardDto,
        CountByLabel, AuditLogDto
    )),
    tags(
        (name = "Auth", description = "Registration, login, logout"),
        (name = "Me", description = "Current user, profile, notifications"),
        (name = "Farms", description = "Farms and memberships (farm-scoped roles)"),
        (name = "Inventory", description = "Farm inventory"),
        (name = "Insights", description = "Stored AI results: soil tests and crop predictions"),
        (name = "Jobs", description = "Durable AI jobs on the PostgreSQL queue"),
        (name = "Schedules", description = "Recurring jobs (cron)"),
        (name = "Admin", description = "Platform administration (ADMIN role)"),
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
