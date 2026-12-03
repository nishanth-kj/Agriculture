use crate::services::{AdminServiceTrait, AuditServiceTrait};
use actix_web::{web, HttpResponse};
use tracing_actix_web::RequestId;

use crate::controllers::auth_controller::rid;
use crate::exceptions::{AppException, ProblemDetails};
use crate::models::{
    AdminDashboardDto, AdminWorkerDto, AuditLogDto, AuditQuery, CreateWorkerRequest,
};
use crate::services::{AdminServiceImpl, AuditServiceImpl};
use crate::utils::AuthUser;
use crate::utils::{Page, PageQuery};

#[utoipa::path(get, path = "/api/v1/admin/workers", tag = "Admin",
    params(PageQuery),
    responses((status = 200, body = Page<AdminWorkerDto>), (status = 403, description = "Not an admin", body = ProblemDetails)),
    security(("bearer" = [])))]
pub async fn list_workers(
    user: AuthUser,
    svc: web::Data<AdminServiceImpl>,
    q: web::Query<PageQuery>,
) -> Result<HttpResponse, AppException> {
    let page = q.into_inner().validate()?;
    Ok(HttpResponse::Ok().json(svc.list_workers(user, page).await?))
}

#[utoipa::path(post, path = "/api/v1/admin/workers", tag = "Admin",
    request_body = CreateWorkerRequest,
    responses((status = 201, body = AdminWorkerDto), (status = 409, description = "Username/email taken", body = ProblemDetails)),
    security(("bearer" = [])))]
pub async fn create_worker(
    user: AuthUser,
    svc: web::Data<AdminServiceImpl>,
    body: web::Json<CreateWorkerRequest>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    user.require_admin()?;
    let body = body.into_inner().validate()?;
    Ok(HttpResponse::Created().json(svc.create_worker(user, body, rid(&request_id)).await?))
}

#[utoipa::path(delete, path = "/api/v1/admin/workers/{id}", tag = "Admin",
    params(("id" = i32, Path)),
    responses((status = 204, description = "Worker deactivated")),
    security(("bearer" = [])))]
pub async fn delete_worker(
    user: AuthUser,
    svc: web::Data<AdminServiceImpl>,
    path: web::Path<i32>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    svc.delete_worker(user, path.into_inner(), rid(&request_id))
        .await?;
    Ok(HttpResponse::NoContent().finish())
}

#[utoipa::path(get, path = "/api/v1/admin/dashboard", tag = "Admin",
    responses((status = 200, body = AdminDashboardDto)),
    security(("bearer" = [])))]
pub async fn dashboard(
    user: AuthUser,
    svc: web::Data<AdminServiceImpl>,
) -> Result<HttpResponse, AppException> {
    Ok(HttpResponse::Ok().json(svc.dashboard(user).await?))
}

#[utoipa::path(get, path = "/api/v1/admin/audit-logs", tag = "Admin",
    params(AuditQuery),
    responses((status = 200, body = Page<AuditLogDto>)),
    security(("bearer" = [])))]
pub async fn audit_logs(
    user: AuthUser,
    svc: web::Data<AuditServiceImpl>,
    q: web::Query<AuditQuery>,
) -> Result<HttpResponse, AppException> {
    user.require_admin()?;
    Ok(HttpResponse::Ok().json(svc.list(q.into_inner()).await?))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/admin")
            .route("/workers", web::get().to(list_workers))
            .route("/workers", web::post().to(create_worker))
            .route("/workers/{id}", web::delete().to(delete_worker))
            .route("/dashboard", web::get().to(dashboard))
            .route("/audit-logs", web::get().to(audit_logs)),
    );
}
