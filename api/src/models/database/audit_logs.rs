use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde_json::Value;

diesel::table! {
    audit_logs (id) {
        id -> Int8,
        actor_user_id -> Nullable<Int4>,
        action -> Text,
        entity_type -> Text,
        entity_id -> Nullable<Text>,
        farm_id -> Nullable<Int4>,
        detail -> Jsonb,
        request_id -> Nullable<Text>,
        created_at -> Timestamptz,
    }
}

pub use self::audit_logs::*;

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = audit_logs, check_for_backend(diesel::pg::Pg))]
pub struct AuditRow {
    pub id: i64,
    pub actor_user_id: Option<i32>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<String>,
    pub farm_id: Option<i32>,
    pub detail: Value,
    pub request_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = audit_logs)]
pub struct NewAudit {
    pub actor_user_id: Option<i32>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<String>,
    pub farm_id: Option<i32>,
    pub detail: Value,
    pub request_id: Option<String>,
}
