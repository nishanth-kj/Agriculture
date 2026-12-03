use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::constants::FarmRole;
use crate::constants::{MAX_PASSWORD_LENGTH, MIN_PASSWORD_LENGTH};
use crate::utils::{validate, AppError};

#[derive(Debug, Deserialize, ToSchema)]
pub struct RegisterRequest {
    pub name: String,
    pub email: Option<String>,
    pub username: Option<String>,
    pub password: String,
}

#[derive(Debug)]
pub struct ValidRegister {
    pub name: String,
    pub email: Option<String>,
    pub username: Option<String>,
    pub password: String,
}

pub fn validate_password(password: &str) -> Result<(), AppError> {
    let len = password.chars().count();
    if !(MIN_PASSWORD_LENGTH..=MAX_PASSWORD_LENGTH).contains(&len) {
        return Err(AppError::BadRequest(format!(
            "`password` must be between {MIN_PASSWORD_LENGTH} and {MAX_PASSWORD_LENGTH} characters"
        )));
    }
    Ok(())
}

impl RegisterRequest {
    pub fn validate(self) -> Result<ValidRegister, AppError> {
        let name = validate::text("name", &self.name, 1, 100)?;
        let email = match self
            .email
            .as_deref()
            .map(str::trim)
            .filter(|e| !e.is_empty())
        {
            Some(e) => Some(validate::email(e)?),
            None => None,
        };
        let username = match self
            .username
            .as_deref()
            .map(str::trim)
            .filter(|u| !u.is_empty())
        {
            Some(u) => Some(validate::username(u)?),
            None => None,
        };
        if email.is_none() && username.is_none() {
            return Err(AppError::BadRequest(
                "either `email` or `username` is required".into(),
            ));
        }
        validate_password(&self.password)?;
        Ok(ValidRegister {
            name,
            email,
            username,
            password: self.password,
        })
    }
}

/// `identifier` is an email or username. `email`/`username` are accepted as aliases
/// because the legacy web login form sends `email`.
#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub identifier: Option<String>,
    pub email: Option<String>,
    pub username: Option<String>,
    pub password: String,
}

impl LoginRequest {
    pub fn identifier(&self) -> Result<String, AppError> {
        self.identifier
            .as_deref()
            .or(self.email.as_deref())
            .or(self.username.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.len() <= 254)
            .map(str::to_string)
            .ok_or_else(|| AppError::BadRequest("`identifier` and `password` are required".into()))
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FarmMembershipSummary {
    pub farm_id: i32,
    pub farm_name: String,
    pub role: FarmRole,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MeDto {
    pub id: i32,
    pub username: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    /// Global role: `ADMIN`, `FARMER` or `WORKER`.
    pub role: String,
    pub farms: Vec<FarmMembershipSummary>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponse {
    /// Also set as the HttpOnly `token` cookie for browsers.
    pub token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub user: MeDto,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateProfileRequest {
    pub name: Option<String>,
    pub phone: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg(email: Option<&str>, username: Option<&str>, pw: &str) -> RegisterRequest {
        RegisterRequest {
            name: "Asha".into(),
            email: email.map(Into::into),
            username: username.map(Into::into),
            password: pw.into(),
        }
    }

    #[test]
    fn register_validation() {
        assert!(reg(Some("a@b.co"), None, "longenough").validate().is_ok());
        assert!(reg(None, Some("asha_k"), "longenough").validate().is_ok());
        assert!(reg(None, None, "longenough").validate().is_err());
        assert!(reg(Some("a@b.co"), None, "short").validate().is_err());
        assert!(reg(Some("bad"), None, "longenough").validate().is_err());
    }

    #[test]
    fn login_identifier_aliases() {
        let l = LoginRequest {
            identifier: None,
            email: Some(" a@b.co ".into()),
            username: None,
            password: "x".into(),
        };
        assert_eq!(l.identifier().unwrap(), "a@b.co");
        let l = LoginRequest {
            identifier: None,
            email: None,
            username: None,
            password: "x".into(),
        };
        assert!(l.identifier().is_err());
    }
}
