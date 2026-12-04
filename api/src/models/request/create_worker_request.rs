use serde::Deserialize;
use utoipa::ToSchema;

use crate::exceptions::AppException;
use crate::utils::validate;

/// Creates a WORKER account and its `worker` record. Unlike the legacy endpoint there is
/// no default password: the caller must supply one.
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateWorkerRequest {
    pub name: String,
    pub username: String,
    pub email: Option<String>,
    pub password: String,
    /// Farm the worker joins as `field_worker`.
    pub farm_id: Option<i32>,
    /// Free-text farm label (legacy field).
    pub farm: Option<String>,
    /// Free-text job title (legacy field), e.g. "Field Technician".
    pub role: Option<String>,
}

impl CreateWorkerRequest {
    pub fn validate(self) -> Result<ValidWorker, AppException> {
        crate::utils::validate::validate_password(&self.password)?;
        Ok(ValidWorker {
            name: validate::text("name", &self.name, 1, 100)?,
            username: validate::username(&self.username)?,
            email: match self
                .email
                .as_deref()
                .map(str::trim)
                .filter(|e| !e.is_empty())
            {
                Some(e) => Some(validate::email(e)?),
                None => None,
            },
            password: self.password,
            farm_id: self.farm_id,
            farm: validate::optional_text("farm", self.farm.as_deref(), 120)?,
            role: validate::optional_text("role", self.role.as_deref(), 120)?,
        })
    }
}

#[derive(Debug)]
pub struct ValidWorker {
    pub name: String,
    pub username: String,
    pub email: Option<String>,
    pub password: String,
    pub farm_id: Option<i32>,
    pub farm: Option<String>,
    pub role: Option<String>,
}
