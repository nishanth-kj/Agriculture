use crate::exceptions::AppException;
use crate::models::{AuditLogDto, AuditQuery};
use crate::utils::Page;

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait AuditServiceTrait: Send + Sync {

    async fn list(&self, q: AuditQuery) -> Result<Page<AuditLogDto>, AppException>;

}
