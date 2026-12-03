use crate::services::{
    FarmServiceTrait, InsightServiceTrait, InventoryServiceTrait, ScheduleServiceTrait,
};
use actix_web::{web, HttpResponse};
use tracing_actix_web::RequestId;
use uuid::Uuid;

use crate::controllers::auth_controller::rid;
use crate::exceptions::AppException;
use crate::models::{
    AddMemberRequest, CreateFarmRequest, CreateInventoryRequest, CreateScheduleRequest,
    CropPredictionDto, FarmDashboardDto, FarmDto, InventoryItemDto, MemberDto, ScheduleDto,
    SoilTestDto, UpdateFarmRequest, UpdateInventoryRequest, UpdateScheduleRequest,
};
use crate::models::{ApiErrorResponse, ApiResponse};
use crate::services::{
    FarmServiceImpl, InsightServiceImpl, InventoryServiceImpl, ScheduleServiceImpl,
};
use crate::utils::AuthUser;
use crate::utils::{Page, PageQuery};

// ---------- Farms ----------

#[utoipa::path(get, path = "/api/v1/farms", tag = "Farms",
    responses((status = 200, description = "Farms the caller belongs to (admins: all)", body = ApiResponse<Vec<FarmDto>>)),
    security(("bearer" = [])))]
pub async fn list_farms(
    user: AuthUser,
    svc: web::Data<FarmServiceImpl>,
) -> Result<HttpResponse, AppException> {
    Ok(ApiResponse::success(svc.list(user).await?))
}

#[utoipa::path(post, path = "/api/v1/farms", tag = "Farms", request_body = CreateFarmRequest,
    responses((status = 201, description = "Farm created; caller becomes farm_owner", body = ApiResponse<FarmDto>),
              (status = 400, description = "Validation error", body = ApiErrorResponse)),
    security(("bearer" = [])))]
pub async fn create_farm(
    user: AuthUser,
    svc: web::Data<FarmServiceImpl>,
    body: web::Json<CreateFarmRequest>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    let body = body.into_inner().validate()?;
    Ok(ApiResponse::created(
        svc.create(user, body, rid(&request_id)).await?,
    ))
}

#[utoipa::path(get, path = "/api/v1/farms/{farm_id}", tag = "Farms",
    params(("farm_id" = i32, Path)),
    responses((status = 200, body = ApiResponse<FarmDto>), (status = 404, description = "Not found or not a member", body = ApiErrorResponse)),
    security(("bearer" = [])))]
pub async fn get_farm(
    user: AuthUser,
    svc: web::Data<FarmServiceImpl>,
    path: web::Path<i32>,
) -> Result<HttpResponse, AppException> {
    Ok(ApiResponse::success(
        svc.get(user, path.into_inner()).await?,
    ))
}

#[utoipa::path(patch, path = "/api/v1/farms/{farm_id}", tag = "Farms",
    params(("farm_id" = i32, Path)), request_body = UpdateFarmRequest,
    responses((status = 200, body = ApiResponse<FarmDto>), (status = 403, description = "Role not allowed", body = ApiErrorResponse)),
    security(("bearer" = [])))]
pub async fn update_farm(
    user: AuthUser,
    svc: web::Data<FarmServiceImpl>,
    path: web::Path<i32>,
    body: web::Json<UpdateFarmRequest>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    let body = body.into_inner().validate()?;
    Ok(ApiResponse::success(
        svc.update(user, path.into_inner(), body, rid(&request_id))
            .await?,
    ))
}

#[utoipa::path(delete, path = "/api/v1/farms/{farm_id}", tag = "Farms",
    params(("farm_id" = i32, Path)),
    responses((status = 200, description = "Farm archived (owner only)", body = ApiResponse<serde_json::Value>)),
    security(("bearer" = [])))]
pub async fn archive_farm(
    user: AuthUser,
    svc: web::Data<FarmServiceImpl>,
    path: web::Path<i32>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    svc.archive(user, path.into_inner(), rid(&request_id))
        .await?;
    Ok(ApiResponse::empty())
}

#[utoipa::path(get, path = "/api/v1/farms/{farm_id}/dashboard", tag = "Farms",
    params(("farm_id" = i32, Path)),
    responses((status = 200, body = ApiResponse<FarmDashboardDto>)),
    security(("bearer" = [])))]
pub async fn farm_dashboard(
    user: AuthUser,
    svc: web::Data<FarmServiceImpl>,
    path: web::Path<i32>,
) -> Result<HttpResponse, AppException> {
    Ok(ApiResponse::success(
        svc.dashboard(user, path.into_inner()).await?,
    ))
}

#[utoipa::path(get, path = "/api/v1/farms/{farm_id}/members", tag = "Farms",
    params(("farm_id" = i32, Path)),
    responses((status = 200, body = ApiResponse<Vec<MemberDto>>)),
    security(("bearer" = [])))]
pub async fn list_members(
    user: AuthUser,
    svc: web::Data<FarmServiceImpl>,
    path: web::Path<i32>,
) -> Result<HttpResponse, AppException> {
    Ok(ApiResponse::success(
        svc.members(user, path.into_inner()).await?,
    ))
}

#[utoipa::path(post, path = "/api/v1/farms/{farm_id}/members", tag = "Farms",
    params(("farm_id" = i32, Path)), request_body = AddMemberRequest,
    responses((status = 200, description = "Member added or role changed (owner only)", body = ApiResponse<MemberDto>),
              (status = 404, description = "User not found", body = ApiErrorResponse)),
    security(("bearer" = [])))]
pub async fn add_member(
    user: AuthUser,
    svc: web::Data<FarmServiceImpl>,
    path: web::Path<i32>,
    body: web::Json<AddMemberRequest>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    Ok(ApiResponse::success(
        svc.add_member(user, path.into_inner(), body.into_inner(), rid(&request_id))
            .await?,
    ))
}

#[utoipa::path(delete, path = "/api/v1/farms/{farm_id}/members/{user_id}", tag = "Farms",
    params(("farm_id" = i32, Path), ("user_id" = i32, Path)),
    responses((status = 200, description = "Removed", body = ApiResponse<serde_json::Value>), (status = 409, description = "Last owner", body = ApiErrorResponse)),
    security(("bearer" = [])))]
pub async fn remove_member(
    user: AuthUser,
    svc: web::Data<FarmServiceImpl>,
    path: web::Path<(i32, i32)>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    let (farm_id, member_id) = path.into_inner();
    svc.remove_member(user, farm_id, member_id, rid(&request_id))
        .await?;
    Ok(ApiResponse::empty())
}

// ---------- Inventory ----------

#[utoipa::path(get, path = "/api/v1/farms/{farm_id}/inventory", tag = "Inventory",
    params(("farm_id" = i32, Path), PageQuery),
    responses((status = 200, body = ApiResponse<Page<InventoryItemDto>>)),
    security(("bearer" = [])))]
pub async fn list_inventory(
    user: AuthUser,
    svc: web::Data<InventoryServiceImpl>,
    path: web::Path<i32>,
    q: web::Query<PageQuery>,
) -> Result<HttpResponse, AppException> {
    let page = q.into_inner().validate()?;
    Ok(ApiResponse::success(
        svc.list(user, path.into_inner(), page).await?,
    ))
}

#[utoipa::path(post, path = "/api/v1/farms/{farm_id}/inventory", tag = "Inventory",
    params(("farm_id" = i32, Path)), request_body = CreateInventoryRequest,
    responses((status = 201, body = ApiResponse<InventoryItemDto>), (status = 403, description = "Role not allowed", body = ApiErrorResponse)),
    security(("bearer" = [])))]
pub async fn create_inventory(
    user: AuthUser,
    svc: web::Data<InventoryServiceImpl>,
    path: web::Path<i32>,
    body: web::Json<CreateInventoryRequest>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    let body = body.into_inner().validate()?;
    Ok(ApiResponse::created(
        svc.create(user, path.into_inner(), body, rid(&request_id))
            .await?,
    ))
}

#[utoipa::path(patch, path = "/api/v1/farms/{farm_id}/inventory/{item_id}", tag = "Inventory",
    params(("farm_id" = i32, Path), ("item_id" = i32, Path)), request_body = UpdateInventoryRequest,
    responses((status = 200, body = ApiResponse<InventoryItemDto>), (status = 404, description = "Not found on this farm", body = ApiErrorResponse)),
    security(("bearer" = [])))]
pub async fn update_inventory(
    user: AuthUser,
    svc: web::Data<InventoryServiceImpl>,
    path: web::Path<(i32, i32)>,
    body: web::Json<UpdateInventoryRequest>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    let (farm_id, item_id) = path.into_inner();
    let body = body.into_inner().validate()?;
    Ok(ApiResponse::success(
        svc.update(user, farm_id, item_id, body, rid(&request_id))
            .await?,
    ))
}

#[utoipa::path(delete, path = "/api/v1/farms/{farm_id}/inventory/{item_id}", tag = "Inventory",
    params(("farm_id" = i32, Path), ("item_id" = i32, Path)),
    responses((status = 200, description = "Deleted", body = ApiResponse<serde_json::Value>), (status = 404, description = "Not found on this farm", body = ApiErrorResponse)),
    security(("bearer" = [])))]
pub async fn delete_inventory(
    user: AuthUser,
    svc: web::Data<InventoryServiceImpl>,
    path: web::Path<(i32, i32)>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    let (farm_id, item_id) = path.into_inner();
    svc.delete(user, farm_id, item_id, rid(&request_id)).await?;
    Ok(ApiResponse::empty())
}

// ---------- Soil tests & predictions ----------

#[utoipa::path(get, path = "/api/v1/farms/{farm_id}/soil-tests", tag = "Insights",
    params(("farm_id" = i32, Path), PageQuery),
    responses((status = 200, description = "Soil tests, newest first. Create one with POST /api/v1/jobs (soil_fertility).", body = ApiResponse<Page<SoilTestDto>>)),
    security(("bearer" = [])))]
pub async fn list_soil_tests(
    user: AuthUser,
    svc: web::Data<InsightServiceImpl>,
    path: web::Path<i32>,
    q: web::Query<PageQuery>,
) -> Result<HttpResponse, AppException> {
    let page = q.into_inner().validate()?;
    Ok(ApiResponse::success(
        svc.soil_tests(user, path.into_inner(), page).await?,
    ))
}

#[utoipa::path(get, path = "/api/v1/farms/{farm_id}/soil-tests/{id}", tag = "Insights",
    params(("farm_id" = i32, Path), ("id" = i32, Path)),
    responses((status = 200, body = ApiResponse<SoilTestDto>), (status = 404, description = "Not found", body = ApiErrorResponse)),
    security(("bearer" = [])))]
pub async fn get_soil_test(
    user: AuthUser,
    svc: web::Data<InsightServiceImpl>,
    path: web::Path<(i32, i32)>,
) -> Result<HttpResponse, AppException> {
    let (farm_id, id) = path.into_inner();
    Ok(ApiResponse::success(
        svc.soil_test(user, farm_id, id).await?,
    ))
}

#[utoipa::path(get, path = "/api/v1/farms/{farm_id}/crop-predictions", tag = "Insights",
    params(("farm_id" = i32, Path), PageQuery),
    responses((status = 200, description = "Crop yield advice, newest first. Create with POST /api/v1/jobs (crop_yield).", body = ApiResponse<Page<CropPredictionDto>>)),
    security(("bearer" = [])))]
pub async fn list_crop_predictions(
    user: AuthUser,
    svc: web::Data<InsightServiceImpl>,
    path: web::Path<i32>,
    q: web::Query<PageQuery>,
) -> Result<HttpResponse, AppException> {
    let page = q.into_inner().validate()?;
    Ok(ApiResponse::success(
        svc.crop_predictions(user, path.into_inner(), page).await?,
    ))
}

// ---------- Schedules ----------

#[utoipa::path(get, path = "/api/v1/farms/{farm_id}/schedules", tag = "Schedules",
    params(("farm_id" = i32, Path)),
    responses((status = 200, body = ApiResponse<Vec<ScheduleDto>>)),
    security(("bearer" = [])))]
pub async fn list_schedules(
    user: AuthUser,
    svc: web::Data<ScheduleServiceImpl>,
    path: web::Path<i32>,
) -> Result<HttpResponse, AppException> {
    Ok(ApiResponse::success(
        svc.list(user, path.into_inner()).await?,
    ))
}

#[utoipa::path(post, path = "/api/v1/farms/{farm_id}/schedules", tag = "Schedules",
    params(("farm_id" = i32, Path)), request_body = CreateScheduleRequest,
    responses((status = 201, body = ApiResponse<ScheduleDto>), (status = 400, description = "Bad cron or input", body = ApiErrorResponse)),
    security(("bearer" = [])))]
pub async fn create_schedule(
    user: AuthUser,
    svc: web::Data<ScheduleServiceImpl>,
    path: web::Path<i32>,
    body: web::Json<CreateScheduleRequest>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    Ok(ApiResponse::created(
        svc.create(user, path.into_inner(), body.into_inner(), rid(&request_id))
            .await?,
    ))
}

#[utoipa::path(patch, path = "/api/v1/farms/{farm_id}/schedules/{id}", tag = "Schedules",
    params(("farm_id" = i32, Path), ("id" = Uuid, Path)), request_body = UpdateScheduleRequest,
    responses((status = 200, body = ApiResponse<ScheduleDto>)),
    security(("bearer" = [])))]
pub async fn update_schedule(
    user: AuthUser,
    svc: web::Data<ScheduleServiceImpl>,
    path: web::Path<(i32, Uuid)>,
    body: web::Json<UpdateScheduleRequest>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    let (farm_id, id) = path.into_inner();
    Ok(ApiResponse::success(
        svc.update(user, farm_id, id, body.into_inner(), rid(&request_id))
            .await?,
    ))
}

#[utoipa::path(delete, path = "/api/v1/farms/{farm_id}/schedules/{id}", tag = "Schedules",
    params(("farm_id" = i32, Path), ("id" = Uuid, Path)),
    responses((status = 200, description = "Deleted", body = ApiResponse<serde_json::Value>)),
    security(("bearer" = [])))]
pub async fn delete_schedule(
    user: AuthUser,
    svc: web::Data<ScheduleServiceImpl>,
    path: web::Path<(i32, Uuid)>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    let (farm_id, id) = path.into_inner();
    svc.delete(user, farm_id, id, rid(&request_id)).await?;
    Ok(ApiResponse::empty())
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/farms")
            .route("", web::get().to(list_farms))
            .route("", web::post().to(create_farm))
            .route("/{farm_id}", web::get().to(get_farm))
            .route("/{farm_id}", web::patch().to(update_farm))
            .route("/{farm_id}", web::delete().to(archive_farm))
            .route("/{farm_id}/dashboard", web::get().to(farm_dashboard))
            .route("/{farm_id}/members", web::get().to(list_members))
            .route("/{farm_id}/members", web::post().to(add_member))
            .route(
                "/{farm_id}/members/{user_id}",
                web::delete().to(remove_member),
            )
            .route("/{farm_id}/inventory", web::get().to(list_inventory))
            .route("/{farm_id}/inventory", web::post().to(create_inventory))
            .route(
                "/{farm_id}/inventory/{item_id}",
                web::patch().to(update_inventory),
            )
            .route(
                "/{farm_id}/inventory/{item_id}",
                web::delete().to(delete_inventory),
            )
            .route("/{farm_id}/soil-tests", web::get().to(list_soil_tests))
            .route("/{farm_id}/soil-tests/{id}", web::get().to(get_soil_test))
            .route(
                "/{farm_id}/crop-predictions",
                web::get().to(list_crop_predictions),
            )
            .route("/{farm_id}/schedules", web::get().to(list_schedules))
            .route("/{farm_id}/schedules", web::post().to(create_schedule))
            .route(
                "/{farm_id}/schedules/{id}",
                web::patch().to(update_schedule),
            )
            .route(
                "/{farm_id}/schedules/{id}",
                web::delete().to(delete_schedule),
            ),
    );
}
