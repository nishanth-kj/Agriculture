use crate::exceptions::AppException;
use crate::models::{InventoryItemDto, ValidInventory, ValidInventoryUpdate};
use crate::utils::AuthUser;
use crate::utils::{Page, ValidPage};

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait InventoryServiceTrait: Send + Sync {

    async fn list(&self, actor: AuthUser, farm_id: i32, page: ValidPage) -> Result<Page<InventoryItemDto>, AppException>;

    async fn create(&self, actor: AuthUser, farm_id: i32, req: ValidInventory, request_id: Option<String>) -> Result<InventoryItemDto, AppException>;

    async fn update(&self, actor: AuthUser, farm_id: i32, item_id: i32, req: ValidInventoryUpdate, request_id: Option<String>) -> Result<InventoryItemDto, AppException>;

    async fn delete(&self, actor: AuthUser, farm_id: i32, item_id: i32, request_id: Option<String>) -> Result<(), AppException>;

}
