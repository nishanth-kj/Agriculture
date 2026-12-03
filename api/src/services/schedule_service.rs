use crate::exceptions::AppException;
use crate::models::{CreateScheduleRequest, ScheduleDto, UpdateScheduleRequest};
use crate::utils::AuthUser;
use uuid::Uuid;

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait ScheduleServiceTrait: Send + Sync {

    async fn list(&self, actor: AuthUser, farm_id: i32) -> Result<Vec<ScheduleDto>, AppException>;

    async fn create(&self, actor: AuthUser, farm_id: i32, req: CreateScheduleRequest, request_id: Option<String>) -> Result<ScheduleDto, AppException>;

    async fn update(&self, actor: AuthUser, farm_id: i32, id: Uuid, req: UpdateScheduleRequest, request_id: Option<String>) -> Result<ScheduleDto, AppException>;

    async fn delete(&self, actor: AuthUser, farm_id: i32, id: Uuid, request_id: Option<String>) -> Result<(), AppException>;

}
