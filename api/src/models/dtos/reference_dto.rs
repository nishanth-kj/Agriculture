use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::constants::{DEFAULT_PAGE_LIMIT, MAX_PAGE_LIMIT, MAX_SEARCH_LENGTH};
use crate::utils::AppError;

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListCropsQuery {
    /// Case-insensitive substring filter on the crop name (max 50 characters).
    pub search: Option<String>,
    /// Page size, 1–100 (default 20).
    pub limit: Option<i64>,
    /// Number of items to skip (default 0).
    pub offset: Option<i64>,
}

/// Query after validation, with defaults applied.
#[derive(Debug, PartialEq, Eq)]
pub struct ValidListCropsQuery {
    pub search: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

impl ListCropsQuery {
    pub fn validate(self) -> Result<ValidListCropsQuery, AppError> {
        let limit = self.limit.unwrap_or(DEFAULT_PAGE_LIMIT);
        if !(1..=MAX_PAGE_LIMIT).contains(&limit) {
            return Err(AppError::BadRequest(format!(
                "limit must be between 1 and {MAX_PAGE_LIMIT}"
            )));
        }

        let offset = self.offset.unwrap_or(0);
        if offset < 0 {
            return Err(AppError::BadRequest("offset must not be negative".into()));
        }

        let search = match self.search.map(|s| s.trim().to_string()) {
            Some(s) if s.chars().count() > MAX_SEARCH_LENGTH => {
                return Err(AppError::BadRequest(format!(
                    "search must be at most {MAX_SEARCH_LENGTH} characters"
                )))
            }
            Some(s) if s.is_empty() => None,
            other => other,
        };

        Ok(ValidListCropsQuery {
            search,
            limit,
            offset,
        })
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CropDto {
    /// Label used by the crop-recommendation model (1–22).
    pub model_label: i32,
    pub name: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(search: Option<&str>, limit: Option<i64>, offset: Option<i64>) -> ListCropsQuery {
        ListCropsQuery {
            search: search.map(String::from),
            limit,
            offset,
        }
    }

    #[test]
    fn defaults_are_applied() {
        let v = q(None, None, None).validate().unwrap();
        assert_eq!(
            v,
            ValidListCropsQuery {
                search: None,
                limit: DEFAULT_PAGE_LIMIT,
                offset: 0
            }
        );
    }

    #[test]
    fn limit_out_of_range_is_rejected() {
        assert!(q(None, Some(0), None).validate().is_err());
        assert!(q(None, Some(MAX_PAGE_LIMIT + 1), None).validate().is_err());
        assert!(q(None, Some(MAX_PAGE_LIMIT), None).validate().is_ok());
    }

    #[test]
    fn negative_offset_is_rejected() {
        assert!(q(None, None, Some(-1)).validate().is_err());
    }

    #[test]
    fn blank_search_is_ignored_and_long_search_rejected() {
        assert_eq!(q(Some("   "), None, None).validate().unwrap().search, None);
        let long = "x".repeat(MAX_SEARCH_LENGTH + 1);
        assert!(q(Some(&long), None, None).validate().is_err());
    }
}
