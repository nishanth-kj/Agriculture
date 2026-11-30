use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};

use crate::models::entities::AuditRow;
use crate::utils::{validate, AppError};

#[derive(Debug, Serialize, ToSchema)]
pub struct UserSummaryDto {
    pub id: i32,
    pub username: String,
    pub name: String,
    pub email: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminWorkerDto {
    pub id: i32,
    pub farm: Option<String>,
    pub role: Option<String>,
    pub farm_id: Option<i32>,
    pub status: i32,
    pub created_at: i64,
    pub user: UserSummaryDto,
}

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

impl CreateWorkerRequest {
    pub fn validate(self) -> Result<ValidWorker, AppError> {
        crate::models::dtos::validate_password(&self.password)?;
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

#[derive(Debug, Serialize, ToSchema)]
pub struct CountByLabel {
    pub label: String,
    pub count: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminDashboardDto {
    pub total_users: i64,
    pub total_farms: i64,
    /// Sum of `selling_price * quantity` over all inventory, decimal string.
    pub total_inventory_value: String,
    pub role_distribution: Vec<CountByLabel>,
    pub jobs_by_status: Vec<CountByLabel>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuditLogDto {
    pub id: i64,
    pub actor_user_id: Option<i32>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<String>,
    pub farm_id: Option<i32>,
    #[schema(value_type = Object)]
    pub detail: Value,
    pub request_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl From<AuditRow> for AuditLogDto {
    fn from(r: AuditRow) -> Self {
        Self {
            id: r.id,
            actor_user_id: r.actor_user_id,
            action: r.action,
            entity_type: r.entity_type,
            entity_id: r.entity_id,
            farm_id: r.farm_id,
            detail: r.detail,
            request_id: r.request_id,
            created_at: r.created_at,
        }
    }
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AuditQuery {
    pub farm_id: Option<i32>,
    pub actor_user_id: Option<i32>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}
