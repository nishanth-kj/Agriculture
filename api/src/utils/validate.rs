//! Small input validators shared by DTO `validate()` methods.

use crate::utils::AppError;

/// Trims `value` and checks its length (in characters) is within `min..=max`.
pub fn text(field: &str, value: &str, min: usize, max: usize) -> Result<String, AppError> {
    let v = value.trim();
    let len = v.chars().count();
    if len < min || len > max {
        return Err(AppError::BadRequest(format!(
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
) -> Result<Option<String>, AppError> {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(v) => text(field, v, 1, max).map(Some),
    }
}

pub fn email(value: &str) -> Result<String, AppError> {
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
        Err(AppError::BadRequest(
            "`email` is not a valid address".into(),
        ))
    }
}

pub fn username(value: &str) -> Result<String, AppError> {
    let v = value.trim();
    let ok = (3..=32).contains(&v.len())
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
    if ok {
        Ok(v.to_string())
    } else {
        Err(AppError::BadRequest(
            "`username` must be 3-32 characters: letters, digits, `_`, `.` or `-`".into(),
        ))
    }
}

pub fn number(field: &str, value: f64, min: f64, max: f64) -> Result<f64, AppError> {
    if value.is_finite() && value >= min && value <= max {
        Ok(value)
    } else {
        Err(AppError::BadRequest(format!(
            "`{field}` must be a number between {min} and {max}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
