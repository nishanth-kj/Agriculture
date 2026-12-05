use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::config::{DATA_GOV_MARKET_PRICES_URL, MARKET_PRICES_CACHE_SECONDS, MARKET_PRICES_LIMIT};
use crate::exceptions::AppException;
use crate::models::MarketPriceDto;
use crate::services::market_price_service::MarketPriceServiceTrait;
use crate::utils::SecretString;

/// Mandi prices from data.gov.in. The API key stays on the server, and results are cached
/// so the provider's rate limit is not hit on every dashboard load.
pub struct MarketPriceServiceImpl {
    client: reqwest::Client,
    api_key: Option<SecretString>,
    cache: Mutex<Option<(Instant, Vec<MarketPriceDto>)>>,
}

#[derive(Deserialize)]
struct Upstream {
    #[serde(default)]
    records: Vec<UpstreamRecord>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct UpstreamRecord {
    commodity: String,
    modal_price: String,
    min_price: String,
    state: String,
    market: String,
    variety: String,
    arrival_date: String,
}

impl MarketPriceServiceImpl {
    pub fn new(api_key: Option<SecretString>) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap_or_default();
        Self {
            client,
            api_key,
            cache: Mutex::new(None),
        }
    }

    fn cached(&self) -> Option<Vec<MarketPriceDto>> {
        let guard = self.cache.lock().ok()?;
        let (at, prices) = guard.as_ref()?;
        (at.elapsed() < Duration::from_secs(MARKET_PRICES_CACHE_SECONDS)).then(|| prices.clone())
    }
}

fn to_dto(r: UpstreamRecord) -> MarketPriceDto {
    let price = if r.modal_price.trim().is_empty() {
        &r.min_price
    } else {
        &r.modal_price
    };
    MarketPriceDto {
        commodity: r.commodity,
        value: price.trim().parse().unwrap_or(0.0),
        state: r.state,
        market: r.market,
        variety: r.variety,
        arrival_date: r.arrival_date,
    }
}

impl MarketPriceServiceTrait for MarketPriceServiceImpl {
    async fn latest(&self) -> Result<Vec<MarketPriceDto>, AppException> {
        if let Some(prices) = self.cached() {
            return Ok(prices);
        }
        let key = self
            .api_key
            .as_ref()
            .ok_or_else(|| AppException::Unavailable("market prices are not configured".into()))?;
        let unavailable = |_| AppException::Unavailable("market prices are unavailable".into());
        let upstream: Upstream = self
            .client
            .get(DATA_GOV_MARKET_PRICES_URL)
            .query(&[
                ("api-key", key.expose()),
                ("format", "json"),
                ("limit", &MARKET_PRICES_LIMIT.to_string()),
            ])
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(unavailable)?
            .json()
            .await
            .map_err(unavailable)?;
        let prices: Vec<MarketPriceDto> = upstream.records.into_iter().map(to_dto).collect();
        if let Ok(mut guard) = self.cache.lock() {
            *guard = Some((Instant::now(), prices.clone()));
        }
        Ok(prices)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modal_price_falls_back_to_min_price() {
        let dto = to_dto(UpstreamRecord {
            commodity: "Onion".into(),
            min_price: "1800".into(),
            ..Default::default()
        });
        assert_eq!(dto.value, 1800.0);
        assert_eq!(dto.commodity, "Onion");
    }

    #[actix_rt::test]
    async fn unconfigured_key_is_unavailable_not_a_crash() {
        let err = MarketPriceServiceImpl::new(None)
            .latest()
            .await
            .unwrap_err();
        assert!(matches!(err, AppException::Unavailable(_)));
    }
}
