use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;

use crate::models::database::AuditLog;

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

impl From<AuditLog> for AuditLogDto {
    fn from(r: AuditLog) -> Self {
        Self {
            id: r.audit_logs_id,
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
