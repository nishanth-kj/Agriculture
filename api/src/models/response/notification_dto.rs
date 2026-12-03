use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::models::database::NotificationRow;

// ---------- Notifications ----------

#[derive(Debug, Serialize, ToSchema)]
pub struct NotificationDto {
    pub id: i64,
    pub farm_id: Option<i32>,
    pub title: String,
    pub body: String,
    pub job_id: Option<Uuid>,
    pub read_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl From<NotificationRow> for NotificationDto {
    fn from(r: NotificationRow) -> Self {
        Self {
            id: r.id,
            farm_id: r.farm_id,
            title: r.title,
            body: r.body,
            job_id: r.job_id,
            read_at: r.read_at,
            created_at: r.created_at,
        }
    }
}
