use crate::exceptions::AppException;
use crate::models::{
    AddMemberRequest, FarmDashboardDto, FarmDto, MemberDto, ValidFarm, ValidFarmUpdate,
};
use crate::utils::db::DbPool;
use crate::utils::AuthUser;

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait FarmServiceTrait: Send + Sync {

    fn pool(&self) -> &DbPool;

    async fn list(&self, actor: AuthUser) -> Result<Vec<FarmDto>, AppException>;

    async fn create(&self, actor: AuthUser, req: ValidFarm, request_id: Option<String>) -> Result<FarmDto, AppException>;

    async fn get(&self, actor: AuthUser, farm_id: i32) -> Result<FarmDto, AppException>;

    async fn update(&self, actor: AuthUser, farm_id: i32, req: ValidFarmUpdate, request_id: Option<String>) -> Result<FarmDto, AppException>;

    async fn archive(&self, actor: AuthUser, farm_id: i32, request_id: Option<String>) -> Result<(), AppException>;

    async fn members(&self, actor: AuthUser, farm_id: i32) -> Result<Vec<MemberDto>, AppException>;

    async fn add_member(&self, actor: AuthUser, farm_id: i32, req: AddMemberRequest, request_id: Option<String>) -> Result<MemberDto, AppException>;

    async fn remove_member(&self, actor: AuthUser, farm_id: i32, member_id: i32, request_id: Option<String>) -> Result<(), AppException>;

    async fn dashboard(&self, actor: AuthUser, farm_id: i32) -> Result<FarmDashboardDto, AppException>;

}
