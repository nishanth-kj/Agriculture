use crate::exceptions::AppException;
use crate::models::MarketPriceDto;

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait MarketPriceServiceTrait: Send + Sync {

    async fn latest(&self) -> Result<Vec<MarketPriceDto>, AppException>;

}
