use crate::exceptions::AppException;
use crate::models::NotificationDto;
use crate::utils::AuthUser;
use crate::utils::{Page, ValidPage};

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait NotificationServiceTrait: Send + Sync {

    async fn list(&self, actor: AuthUser, page: ValidPage) -> Result<Page<NotificationDto>, AppException>;

    async fn mark_read(&self, actor: AuthUser, id: i64) -> Result<NotificationDto, AppException>;

}
