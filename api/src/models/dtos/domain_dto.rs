use std::str::FromStr;

use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::constants::{DEFAULT_PAGE_LIMIT, MAX_PAGE_LIMIT};
use crate::models::entities::{CropPredictionRow, SoilRow, StockRow};
use crate::utils::{validate, AppError};

/// Common `limit`/`offset` query for list endpoints.
#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PageQuery {
    /// 1-100, default 20.
    pub limit: Option<i64>,
    /// Default 0.
    pub offset: Option<i64>,
    /// Optional case-insensitive name filter (max 50 characters).
    pub search: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ValidPage {
    pub limit: i64,
    pub offset: i64,
    pub search: Option<String>,
}

impl PageQuery {
    pub fn validate(self) -> Result<ValidPage, AppError> {
        let limit = self.limit.unwrap_or(DEFAULT_PAGE_LIMIT);
        if !(1..=MAX_PAGE_LIMIT).contains(&limit) {
            return Err(AppError::BadRequest(format!(
                "`limit` must be between 1 and {MAX_PAGE_LIMIT}"
            )));
        }
        let offset = self.offset.unwrap_or(0);
        if offset < 0 {
            return Err(AppError::BadRequest("`offset` must be 0 or greater".into()));
        }
        let search = validate::optional_text("search", self.search.as_deref(), 50)?;
        Ok(ValidPage {
            limit,
            offset,
            search,
        })
    }
}

// ---------- Inventory ----------

#[derive(Debug, Serialize, ToSchema)]
pub struct InventoryItemDto {
    pub id: i32,
    pub farm_id: Option<i32>,
    pub name: String,
    pub quantity: i32,
    pub location: String,
    /// Decimal string with 2 places, e.g. `"19.50"`.
    pub cost: String,
    pub selling_price: String,
    pub created_at: i64,
    pub updated_at: i64,
}

impl From<StockRow> for InventoryItemDto {
    fn from(r: StockRow) -> Self {
        Self {
            id: r.id,
            farm_id: r.farm_id,
            name: r.name,
            quantity: r.quantity,
            location: r.location,
            cost: money_string(&r.cost),
            selling_price: money_string(&r.selling_price),
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

pub fn money_string(v: &BigDecimal) -> String {
    v.with_scale_round(2, bigdecimal::RoundingMode::HalfEven)
        .to_string()
}

pub fn money(field: &str, v: f64) -> Result<BigDecimal, AppError> {
    validate::number(field, v, 0.0, 9_999_999_999.99)?;
    BigDecimal::from_str(&format!("{v:.2}"))
        .map_err(|_| AppError::BadRequest(format!("`{field}` is not a valid amount")))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateInventoryRequest {
    pub name: String,
    pub quantity: i32,
    pub location: String,
    pub cost: f64,
    pub selling_price: f64,
}

#[derive(Debug, Clone)]
pub struct ValidInventory {
    pub name: String,
    pub quantity: i32,
    pub location: String,
    pub cost: BigDecimal,
    pub selling_price: BigDecimal,
}

fn quantity(q: i32) -> Result<i32, AppError> {
    if (0..=100_000_000).contains(&q) {
        Ok(q)
    } else {
        Err(AppError::BadRequest(
            "`quantity` must be between 0 and 100000000".into(),
        ))
    }
}

impl CreateInventoryRequest {
    pub fn validate(self) -> Result<ValidInventory, AppError> {
        Ok(ValidInventory {
            name: validate::text("name", &self.name, 1, 120)?,
            quantity: quantity(self.quantity)?,
            location: validate::text("location", &self.location, 1, 200)?,
            cost: money("cost", self.cost)?,
            selling_price: money("selling_price", self.selling_price)?,
        })
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateInventoryRequest {
    pub name: Option<String>,
    pub quantity: Option<i32>,
    pub location: Option<String>,
    pub cost: Option<f64>,
    pub selling_price: Option<f64>,
}

#[derive(Debug, Default)]
pub struct ValidInventoryUpdate {
    pub name: Option<String>,
    pub quantity: Option<i32>,
    pub location: Option<String>,
    pub cost: Option<BigDecimal>,
    pub selling_price: Option<BigDecimal>,
}

impl UpdateInventoryRequest {
    pub fn validate(self) -> Result<ValidInventoryUpdate, AppError> {
        let v = ValidInventoryUpdate {
            name: self
                .name
                .as_deref()
                .map(|n| validate::text("name", n, 1, 120))
                .transpose()?,
            quantity: self.quantity.map(quantity).transpose()?,
            location: self
                .location
                .as_deref()
                .map(|n| validate::text("location", n, 1, 200))
                .transpose()?,
            cost: self.cost.map(|c| money("cost", c)).transpose()?,
            selling_price: self
                .selling_price
                .map(|c| money("selling_price", c))
                .transpose()?,
        };
        if v.name.is_none()
            && v.quantity.is_none()
            && v.location.is_none()
            && v.cost.is_none()
            && v.selling_price.is_none()
        {
            return Err(AppError::BadRequest("no fields to update".into()));
        }
        Ok(v)
    }
}

// ---------- Soil tests ----------

/// The 12 soil parameters used by the soil-fertility model, in the field names the
/// model was trained on.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[allow(non_snake_case)]
pub struct SoilParameters {
    pub N: f64,
    pub P: f64,
    pub K: f64,
    pub pH: f64,
    pub EC: f64,
    pub OC: f64,
    pub S: f64,
    pub Zn: f64,
    pub Fe: f64,
    pub Cu: f64,
    pub Mn: f64,
    pub B: f64,
}

impl SoilParameters {
    pub fn validate(&self) -> Result<(), AppError> {
        let fields = [
            ("N", self.N, 10_000.0),
            ("P", self.P, 10_000.0),
            ("K", self.K, 10_000.0),
            ("EC", self.EC, 100.0),
            ("OC", self.OC, 100.0),
            ("S", self.S, 10_000.0),
            ("Zn", self.Zn, 1_000.0),
            ("Fe", self.Fe, 1_000.0),
            ("Cu", self.Cu, 1_000.0),
            ("Mn", self.Mn, 1_000.0),
            ("B", self.B, 1_000.0),
        ];
        for (name, value, max) in fields {
            validate::number(name, value, 0.0, max)?;
        }
        validate::number("pH", self.pH, 0.0, 14.0)?;
        Ok(())
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SoilTestDto {
    pub id: i32,
    pub farm_id: Option<i32>,
    pub parameters: SoilParameters,
    pub fertility_class: String,
    pub confidence: f64,
    pub created_at: i64,
}

impl From<SoilRow> for SoilTestDto {
    fn from(r: SoilRow) -> Self {
        Self {
            id: r.id,
            farm_id: r.farm_id,
            parameters: SoilParameters {
                N: r.n,
                P: r.p,
                K: r.k,
                pH: r.ph,
                EC: r.ec,
                OC: r.oc,
                S: r.s,
                Zn: r.zn,
                Fe: r.fe,
                Cu: r.cu,
                Mn: r.mn,
                B: r.b,
            },
            fertility_class: r.fertility_class,
            confidence: r.confidence,
            created_at: r.created_at,
        }
    }
}

// ---------- Crop predictions ----------

#[derive(Debug, Serialize, ToSchema)]
pub struct CropPredictionDto {
    pub id: i32,
    pub farm_id: Option<i32>,
    pub soil_test_id: Option<i32>,
    pub crop: String,
    pub state: String,
    pub season: String,
    pub area_hectares: f64,
    pub custom_question: Option<String>,
    pub prediction: Option<String>,
    pub yield_per_hectare: Option<String>,
    pub total_yield: Option<String>,
    pub profitability: Option<String>,
    pub techniques: Option<String>,
    pub created_at: i64,
}

impl From<CropPredictionRow> for CropPredictionDto {
    fn from(r: CropPredictionRow) -> Self {
        Self {
            id: r.id,
            farm_id: r.farm_id,
            soil_test_id: r.soil_data_id,
            crop: r.crop,
            state: r.state,
            season: r.season,
            area_hectares: r.area_hectares,
            custom_question: r.custom_question,
            prediction: r.prediction,
            yield_per_hectare: r.yield_per_hectare,
            total_yield: r.total_yield,
            profitability: r.profitability,
            techniques: r.techniques,
            created_at: r.created_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_is_rounded_to_two_places() {
        assert_eq!(money_string(&money("cost", 19.5).unwrap()), "19.50");
        assert!(money("cost", -1.0).is_err());
    }

    #[test]
    fn inventory_update_requires_a_field() {
        let empty = UpdateInventoryRequest {
            name: None,
            quantity: None,
            location: None,
            cost: None,
            selling_price: None,
        };
        assert!(empty.validate().is_err());
    }

    #[test]
    fn soil_ph_is_bounded() {
        let mut s = SoilParameters {
            N: 1.0,
            P: 1.0,
            K: 1.0,
            pH: 6.5,
            EC: 0.5,
            OC: 0.7,
            S: 10.0,
            Zn: 0.8,
            Fe: 1.5,
            Cu: 0.9,
            Mn: 0.6,
            B: 0.4,
        };
        assert!(s.validate().is_ok());
        s.pH = 15.0;
        assert!(s.validate().is_err());
    }

    #[test]
    fn page_query_bounds() {
        assert!(PageQuery {
            limit: Some(0),
            ..Default::default()
        }
        .validate()
        .is_err());
        let p = PageQuery::default().validate().unwrap();
        assert_eq!((p.limit, p.offset), (DEFAULT_PAGE_LIMIT, 0));
    }
}
