use crate::services::ReferenceServiceTrait;
use actix_web::{web, HttpResponse};

use crate::exceptions::AppException;
use crate::models::{ApiErrorResponse, ApiResponse};
use crate::models::{CropDto, ListCropsQuery};
use crate::services::ReferenceServiceImpl;
use crate::utils::Page;

/// Crops supported by the crop-recommendation model.
#[utoipa::path(
    get,
    path = "/api/v1/reference/crops",
    tag = "Reference",
    params(ListCropsQuery),
    responses(
        (status = 200, description = "Page of crops", body = ApiResponse<Page<CropDto>>),
        (status = 400, description = "Invalid query parameters", body = ApiErrorResponse)
    )
)]
pub async fn list_crops(
    service: web::Data<ReferenceServiceImpl>,
    query: web::Query<ListCropsQuery>,
) -> Result<HttpResponse, AppException> {
    let valid = query.into_inner().validate()?;
    Ok(ApiResponse::success(service.list_crops(&valid)))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/reference").route("/crops", web::get().to(list_crops)));
}
