use crate::exceptions::AppException;
use crate::models::{CropPredictionDto, SoilTestDto};
use crate::utils::AuthUser;
use crate::utils::{Page, ValidPage};

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait InsightServiceTrait: Send + Sync {

    async fn soil_tests(&self, actor: AuthUser, farm_id: i32, page: ValidPage) -> Result<Page<SoilTestDto>, AppException>;

    async fn soil_test(&self, actor: AuthUser, farm_id: i32, id: i32) -> Result<SoilTestDto, AppException>;

    async fn crop_predictions(&self, actor: AuthUser, farm_id: i32, page: ValidPage) -> Result<Page<CropPredictionDto>, AppException>;

}
