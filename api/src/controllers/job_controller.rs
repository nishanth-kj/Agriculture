use crate::services::JobServiceTrait;
use actix_web::{web, HttpRequest, HttpResponse};
use tracing_actix_web::RequestId;
use uuid::Uuid;

use crate::controllers::auth_controller::rid;
use crate::exceptions::AppException;
use crate::models::{ApiErrorResponse, ApiResponse};
use crate::models::{CreateJobRequest, JobDto, JobTypeDto, ListJobsQuery, WaitQuery};
use crate::services::JobServiceImpl;
use crate::utils::job_types::JOB_TYPES;
use crate::utils::AuthUser;
use crate::utils::Page;

#[utoipa::path(post, path = "/api/v1/jobs", tag = "Jobs",
    request_body = CreateJobRequest,
    params(WaitQuery, ("Idempotency-Key" = Option<String>, Header, description = "Repeat-safe submission key (1-200 chars)")),
    responses(
        (status = 200, description = "Finished inline (`?wait=true`) or idempotent replay of a finished job", body = ApiResponse<JobDto>),
        (status = 202, description = "Queued (`PENDING`); poll `GET /api/v1/jobs/{id}`", body = ApiResponse<JobDto>),
        (status = 400, description = "Invalid type or input", body = ApiErrorResponse),
        (status = 409, description = "Idempotency-Key reused with a different request", body = ApiErrorResponse)
    ),
    security(("bearer" = [])))]
pub async fn create_job(
    req: HttpRequest,
    user: AuthUser,
    svc: web::Data<JobServiceImpl>,
    q: web::Query<WaitQuery>,
    body: web::Json<CreateJobRequest>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    let key = req
        .headers()
        .get("idempotency-key")
        .map(|v| {
            v.to_str()
                .map(|s| s.trim().to_string())
                .map_err(|_| AppException::BadRequest("Idempotency-Key must be ASCII".into()))
        })
        .transpose()?;
    let outcome = svc
        .submit(
            user,
            body.into_inner(),
            key,
            q.wait.unwrap_or(false),
            rid(&request_id),
        )
        .await?;
    Ok(if outcome.finished {
        ApiResponse::success(outcome.job)
    } else {
        ApiResponse::accepted(outcome.job)
    })
}

#[utoipa::path(get, path = "/api/v1/jobs", tag = "Jobs",
    params(ListJobsQuery),
    responses((status = 200, body = ApiResponse<Page<JobDto>>)),
    security(("bearer" = [])))]
pub async fn list_jobs(
    user: AuthUser,
    svc: web::Data<JobServiceImpl>,
    q: web::Query<ListJobsQuery>,
) -> Result<HttpResponse, AppException> {
    Ok(ApiResponse::success(svc.list(user, q.into_inner()).await?))
}

#[utoipa::path(get, path = "/api/v1/jobs/types", tag = "Jobs",
    responses((status = 200, description = "Supported job types", body = ApiResponse<Vec<JobTypeDto>>)))]
pub async fn job_types() -> HttpResponse {
    let types: Vec<JobTypeDto> = JOB_TYPES
        .iter()
        .map(|s| JobTypeDto {
            job_type: s.name,
            description: s.description,
            sync_allowed: s.sync_allowed,
            schedulable: s.schedulable,
            max_attempts: s.max_attempts,
        })
        .collect();
    ApiResponse::success(types)
}

#[utoipa::path(get, path = "/api/v1/jobs/{id}", tag = "Jobs",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ApiResponse<JobDto>), (status = 404, description = "Not found", body = ApiErrorResponse)),
    security(("bearer" = [])))]
pub async fn get_job(
    user: AuthUser,
    svc: web::Data<JobServiceImpl>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppException> {
    Ok(ApiResponse::success(
        svc.get(user, path.into_inner()).await?,
    ))
}

#[utoipa::path(post, path = "/api/v1/jobs/{id}/cancel", tag = "Jobs",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ApiResponse<JobDto>), (status = 409, description = "Already started or finished", body = ApiErrorResponse)),
    security(("bearer" = [])))]
pub async fn cancel_job(
    user: AuthUser,
    svc: web::Data<JobServiceImpl>,
    path: web::Path<Uuid>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    Ok(ApiResponse::success(
        svc.cancel(user, path.into_inner(), rid(&request_id))
            .await?,
    ))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/jobs")
            .route("", web::post().to(create_job))
            .route("", web::get().to(list_jobs))
            .route("/types", web::get().to(job_types))
            .route("/{id}", web::get().to(get_job))
            .route("/{id}/cancel", web::post().to(cancel_job)),
    );
}
