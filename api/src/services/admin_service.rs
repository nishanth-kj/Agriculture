use crate::exceptions::AppException;
use crate::models::{AdminDashboardDto, AdminWorkerDto, ValidWorker};
use crate::utils::AuthUser;
use crate::utils::{Page, ValidPage};

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait AdminServiceTrait: Send + Sync {

    async fn list_workers(&self, actor: AuthUser, page: ValidPage) -> Result<Page<AdminWorkerDto>, AppException>;

    async fn create_worker(&self, actor: AuthUser, req: ValidWorker, request_id: Option<String>) -> Result<AdminWorkerDto, AppException>;

    async fn delete_worker(&self, actor: AuthUser, worker_id: i32, request_id: Option<String>) -> Result<(), AppException>;

    async fn dashboard(&self, actor: AuthUser) -> Result<AdminDashboardDto, AppException>;

    async fn bootstrap_admin(&self, username: &str, email: Option<&str>, password: &str) -> Result<i32, AppException>;

}
