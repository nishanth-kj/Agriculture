use serde::Deserialize;
use utoipa::ToSchema;

use crate::exceptions::AppException;
use crate::utils::validate;
use crate::utils::validate::validate_password;

#[derive(Debug, Deserialize, ToSchema)]
pub struct RegisterRequest {
    pub name: String,
    pub email: Option<String>,
    pub username: Option<String>,
    pub password: String,
}

impl RegisterRequest {
    pub fn validate(self) -> Result<ValidRegister, AppException> {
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
            return Err(AppException::BadRequest(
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

#[derive(Debug)]
pub struct ValidRegister {
    pub name: String,
    pub email: Option<String>,
    pub username: Option<String>,
    pub password: String,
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
}
