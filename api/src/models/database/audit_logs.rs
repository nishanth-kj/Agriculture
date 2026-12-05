use chrono::{DateTime, Utc};
use diesel::pg::PgConnection;
use diesel::prelude::*;
use serde_json::{json, Value};

// ---------------------------------------------------------
// 1. Diesel Table Definition
// ---------------------------------------------------------
diesel::table! {
    audit_logs (audit_logs_id) {
        audit_logs_id -> Int8,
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

// ---------------------------------------------------------
// 2. Struct
// ---------------------------------------------------------
#[derive(Debug, Clone, Default, Queryable, Selectable, Identifiable, Insertable, AsChangeset)]
#[diesel(table_name = audit_logs)]
#[diesel(primary_key(audit_logs_id))]
#[diesel(treat_none_as_null = true)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct AuditLog {
    #[diesel(skip_insertion)]
    pub audit_logs_id: i64,
    pub actor_user_id: Option<i32>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<String>,
    pub farm_id: Option<i32>,
    pub detail: Value,
    pub request_id: Option<String>,
    #[diesel(skip_insertion)]
    pub created_at: DateTime<Utc>,
}

// ---------------------------------------------------------
// 3. Impl Struct (Query Functions)
// ---------------------------------------------------------
impl AuditLog {
    /// Starts an entry: `AuditLog::new(actor, "farm.create", "farm").entity(id).farm(..)`.
    pub fn new(actor: Option<i32>, act: &str, kind: &str) -> Self {
        Self {
            actor_user_id: actor,
            action: act.to_string(),
            entity_type: kind.to_string(),
            detail: json!({}),
            ..Default::default()
        }
    }

    pub fn entity(mut self, id: impl ToString) -> Self {
        self.entity_id = Some(id.to_string());
        self
    }

    pub fn farm(mut self, f_id: Option<i32>) -> Self {
        self.farm_id = f_id;
        self
    }

    pub fn detail(mut self, value: Value) -> Self {
        self.detail = value;
        self
    }

    pub fn request(mut self, req_id: Option<String>) -> Self {
        self.request_id = req_id;
        self
    }

    pub fn find_by_id(conn: &mut PgConnection, id: i64) -> QueryResult<Self> {
        audit_logs::table
            .find(id)
            .select(Self::as_select())
            .first(conn)
    }

    pub fn create(conn: &mut PgConnection, row: &Self) -> QueryResult<usize> {
        diesel::insert_into(audit_logs::table)
            .values(row)
            .execute(conn)
    }
}
