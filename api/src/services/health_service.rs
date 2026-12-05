use crate::exceptions::AppException;

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait HealthServiceTrait: Send + Sync {

    fn ping_database(&self) -> Result<(), AppException>;

}
