use crate::services::JobServiceTrait;
use actix_web::{web, HttpRequest, HttpResponse};
use tracing_actix_web::RequestId;
use uuid::Uuid;

use crate::controllers::auth_controller::rid;
use crate::exceptions::{AppException, ProblemDetails};
use crate::models::{CreateJobRequest, JobDto, JobTypeDto, ListJobsQuery, WaitQuery};
use crate::services::JobServiceImpl;
use crate::utils::job_types::JOB_TYPES;
use crate::utils::AuthUser;
use crate::utils::Page;

#[utoipa::path(post, path = "/api/v1/jobs", tag = "Jobs",
    request_body = CreateJobRequest,
    params(WaitQuery, ("Idempotency-Key" = Option<String>, Header, description = "Repeat-safe submission key (1-200 chars)")),
    responses(
        (status = 200, description = "Finished inline (`?wait=true`) or idempotent replay of a finished job", body = JobDto),
        (status = 202, description = "Queued (`PENDING`); poll `GET /api/v1/jobs/{id}`", body = JobDto),
        (status = 400, description = "Invalid type or input", body = ProblemDetails),
        (status = 409, description = "Idempotency-Key reused with a different request", body = ProblemDetails)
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
        HttpResponse::Ok().json(outcome.job)
    } else {
        HttpResponse::Accepted().json(outcome.job)
    })
}

#[utoipa::path(get, path = "/api/v1/jobs", tag = "Jobs",
    params(ListJobsQuery),
    responses((status = 200, body = Page<JobDto>)),
    security(("bearer" = [])))]
pub async fn list_jobs(
    user: AuthUser,
    svc: web::Data<JobServiceImpl>,
    q: web::Query<ListJobsQuery>,
) -> Result<HttpResponse, AppException> {
    Ok(HttpResponse::Ok().json(svc.list(user, q.into_inner()).await?))
}

#[utoipa::path(get, path = "/api/v1/jobs/types", tag = "Jobs",
    responses((status = 200, description = "Supported job types", body = Vec<JobTypeDto>)))]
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
    HttpResponse::Ok().json(types)
}

#[utoipa::path(get, path = "/api/v1/jobs/{id}", tag = "Jobs",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = JobDto), (status = 404, description = "Not found", body = ProblemDetails)),
    security(("bearer" = [])))]
pub async fn get_job(
    user: AuthUser,
    svc: web::Data<JobServiceImpl>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppException> {
    Ok(HttpResponse::Ok().json(svc.get(user, path.into_inner()).await?))
}

#[utoipa::path(post, path = "/api/v1/jobs/{id}/cancel", tag = "Jobs",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = JobDto), (status = 409, description = "Already started or finished", body = ProblemDetails)),
    security(("bearer" = [])))]
pub async fn cancel_job(
    user: AuthUser,
    svc: web::Data<JobServiceImpl>,
    path: web::Path<Uuid>,
    request_id: RequestId,
) -> Result<HttpResponse, AppException> {
    Ok(HttpResponse::Ok().json(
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
