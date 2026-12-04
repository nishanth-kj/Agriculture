use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::exceptions::AppException;
use crate::utils::validate;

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
    pub fn validate(&self) -> Result<(), AppException> {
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
