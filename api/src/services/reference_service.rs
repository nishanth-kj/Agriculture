use crate::models::{CropDto, ValidListCropsQuery};
use crate::utils::Page;

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait ReferenceServiceTrait: Send + Sync {

    fn list_crops(&self, query: &ValidListCropsQuery) -> Page<CropDto>;

}
