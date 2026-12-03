use serde::Deserialize;
use utoipa::ToSchema;

use crate::exceptions::AppException;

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
    pub fn identifier(&self) -> Result<String, AppException> {
        self.identifier
            .as_deref()
            .or(self.email.as_deref())
            .or(self.username.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.len() <= 254)
            .map(str::to_string)
            .ok_or_else(|| {
                AppException::BadRequest("`identifier` and `password` are required".into())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
