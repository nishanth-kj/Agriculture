use crate::exceptions::AppException;

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait SeedServiceTrait: Send + Sync {

    async fn run(&self) -> Result<(), AppException>;

}
