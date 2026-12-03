//! Small input validators shared by DTO `validate()` methods.

use std::str::FromStr;

use bigdecimal::BigDecimal;

use crate::config::{MAX_PASSWORD_LENGTH, MIN_PASSWORD_LENGTH};
use crate::exceptions::AppException;

/// Trims `value` and checks its length (in characters) is within `min..=max`.
pub fn text(field: &str, value: &str, min: usize, max: usize) -> Result<String, AppException> {
    let v = value.trim();
    let len = v.chars().count();
    if len < min || len > max {
        return Err(AppException::BadRequest(format!(
            "`{field}` must be between {min} and {max} characters"
        )));
    }
    Ok(v.to_string())
}

/// Like [`text`] but `None`/blank becomes `None`.
pub fn optional_text(
    field: &str,
    value: Option<&str>,
    max: usize,
) -> Result<Option<String>, AppException> {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(v) => text(field, v, 1, max).map(Some),
    }
}

pub fn email(value: &str) -> Result<String, AppException> {
    let v = value.trim().to_ascii_lowercase();
    let valid = v.len() <= 254
        && v.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        })
        && !v.contains(char::is_whitespace);
    if valid {
        Ok(v)
    } else {
        Err(AppException::BadRequest(
            "`email` is not a valid address".into(),
        ))
    }
}

pub fn username(value: &str) -> Result<String, AppException> {
    let v = value.trim();
    let ok = (3..=32).contains(&v.len())
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
    if ok {
        Ok(v.to_string())
    } else {
        Err(AppException::BadRequest(
            "`username` must be 3-32 characters: letters, digits, `_`, `.` or `-`".into(),
        ))
    }
}

pub fn number(field: &str, value: f64, min: f64, max: f64) -> Result<f64, AppException> {
    if value.is_finite() && value >= min && value <= max {
        Ok(value)
    } else {
        Err(AppException::BadRequest(format!(
            "`{field}` must be a number between {min} and {max}"
        )))
    }
}

pub fn validate_password(password: &str) -> Result<(), AppException> {
    let len = password.chars().count();
    if !(MIN_PASSWORD_LENGTH..=MAX_PASSWORD_LENGTH).contains(&len) {
        return Err(AppException::BadRequest(format!(
            "`password` must be between {MIN_PASSWORD_LENGTH} and {MAX_PASSWORD_LENGTH} characters"
        )));
    }
    Ok(())
}

pub fn money_string(v: &BigDecimal) -> String {
    v.with_scale_round(2, bigdecimal::RoundingMode::HalfEven)
        .to_string()
}

pub fn money(field: &str, v: f64) -> Result<BigDecimal, AppException> {
    number(field, v, 0.0, 9_999_999_999.99)?;
    BigDecimal::from_str(&format!("{v:.2}"))
        .map_err(|_| AppException::BadRequest(format!("`{field}` is not a valid amount")))
}

pub fn quantity(q: i32) -> Result<i32, AppException> {
    if (0..=100_000_000).contains(&q) {
        Ok(q)
    } else {
        Err(AppException::BadRequest(
            "`quantity` must be between 0 and 100000000".into(),
        ))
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
    fn validators() {
        assert_eq!(text("name", "  Asha ", 1, 10).unwrap(), "Asha");
        assert!(text("name", "   ", 1, 10).is_err());
        assert_eq!(optional_text("x", Some("  "), 5).unwrap(), None);
        assert_eq!(email(" A@Example.com ").unwrap(), "a@example.com");
        assert!(email("nope").is_err());
        assert!(email("a@b").is_err());
        assert!(username("ok_user.1").is_ok());
        assert!(username("no spaces").is_err());
        assert!(number("ph", 7.0, 0.0, 14.0).is_ok());
        assert!(number("ph", f64::NAN, 0.0, 14.0).is_err());
    }
}
