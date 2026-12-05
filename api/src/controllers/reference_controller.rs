use crate::services::{MarketPriceServiceTrait, ReferenceServiceTrait};
use actix_web::{web, HttpResponse};

use crate::exceptions::AppException;
use crate::models::{ApiErrorResponse, ApiResponse};
use crate::models::{CropDto, ListCropsQuery, MarketPriceDto};
use crate::services::{MarketPriceServiceImpl, ReferenceServiceImpl};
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

/// Latest mandi prices (data.gov.in), cached for 15 minutes. The provider key stays on the server.
#[utoipa::path(
    get,
    path = "/api/v1/reference/market-prices",
    tag = "Reference",
    responses(
        (status = 200, description = "Latest market prices", body = ApiResponse<Vec<MarketPriceDto>>),
        (status = 503, description = "Not configured or the provider is unavailable", body = ApiErrorResponse)
    )
)]
pub async fn market_prices(
    service: web::Data<MarketPriceServiceImpl>,
) -> Result<HttpResponse, AppException> {
    Ok(ApiResponse::success(service.latest().await?))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/reference")
            .route("/crops", web::get().to(list_crops))
            .route("/market-prices", web::get().to(market_prices)),
    );
}
