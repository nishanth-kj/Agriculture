use crate::exceptions::AppException;
use crate::models::{
    AuthOutcome, ChangePasswordRequest, MeDto, UpdateProfileRequest, ValidRegister,
};
use crate::utils::AuthUser;

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait AuthServiceTrait: Send + Sync {

    fn token_ttl_seconds(&self) -> i64;

    async fn register(&self, req: ValidRegister, request_id: Option<String>) -> Result<AuthOutcome, AppException>;

    async fn login(&self, identifier: String, password: String, request_id: Option<String>) -> Result<AuthOutcome, AppException>;

    async fn logout(&self, user_id: i32, request_id: Option<String>) -> Result<(), AppException>;

    async fn change_password(&self, user_id: i32, req: ChangePasswordRequest, request_id: Option<String>) -> Result<AuthOutcome, AppException>;

    async fn authenticate(&self, token: &str) -> Result<AuthUser, AppException>;

    async fn me(&self, user_id: i32) -> Result<MeDto, AppException>;

    async fn update_profile(&self, user_id: i32, req: UpdateProfileRequest) -> Result<MeDto, AppException>;

}
