use serde::Deserialize;
use utoipa::IntoParams;

use crate::config::{DEFAULT_PAGE_LIMIT, MAX_PAGE_LIMIT};
use crate::exceptions::AppException;
use crate::utils::validate;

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

impl PageQuery {
    pub fn validate(self) -> Result<ValidPage, AppException> {
        let limit = self.limit.unwrap_or(DEFAULT_PAGE_LIMIT);
        if !(1..=MAX_PAGE_LIMIT).contains(&limit) {
            return Err(AppException::BadRequest(format!(
                "`limit` must be between 1 and {MAX_PAGE_LIMIT}"
            )));
        }
        let offset = self.offset.unwrap_or(0);
        if offset < 0 {
            return Err(AppException::BadRequest(
                "`offset` must be 0 or greater".into(),
            ));
        }
        let search = validate::optional_text("search", self.search.as_deref(), 50)?;
        Ok(ValidPage {
            limit,
            offset,
            search,
        })
    }
}

#[derive(Debug, Clone)]
pub struct ValidPage {
    pub limit: i64,
    pub offset: i64,
    pub search: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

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
