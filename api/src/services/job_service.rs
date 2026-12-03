use crate::exceptions::AppException;
use crate::models::{CreateJobRequest, JobDto, ListJobsQuery, SubmitOutcome};
use crate::utils::AuthUser;
use crate::utils::Page;
use uuid::Uuid;

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait JobServiceTrait: Send + Sync {

    async fn submit(&self, actor: AuthUser, req: CreateJobRequest, idempotency_key: Option<String>, wait: bool, request_id: Option<String>) -> Result<SubmitOutcome, AppException>;

    async fn get(&self, actor: AuthUser, id: Uuid) -> Result<JobDto, AppException>;

    async fn list(&self, actor: AuthUser, q: ListJobsQuery) -> Result<Page<JobDto>, AppException>;

    async fn cancel(&self, actor: AuthUser, id: Uuid, request_id: Option<String>) -> Result<JobDto, AppException>;

}
