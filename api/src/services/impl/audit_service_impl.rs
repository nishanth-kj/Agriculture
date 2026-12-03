//! Append-only audit log (ADR-0002). Writes happen inside the same transaction as the
//! change they describe, so an audited change cannot commit without its audit row.

use crate::services::audit_service::AuditServiceTrait;
use diesel::prelude::*;
use diesel::PgConnection;
use serde_json::{json, Value};

use crate::exceptions::AppException;
use crate::models::database::audit_logs;
use crate::models::database::{AuditRow, NewAudit};
use crate::models::{AuditLogDto, AuditQuery};
use crate::utils::db::{self, DbPool};
use crate::utils::Page;

impl NewAudit {
    pub fn new(actor: Option<i32>, action: &str, entity_type: &str) -> Self {
        Self {
            actor_user_id: actor,
            action: action.to_string(),
            entity_type: entity_type.to_string(),
            entity_id: None,
            farm_id: None,
            detail: json!({}),
            request_id: None,
        }
    }
    pub fn entity(mut self, id: impl ToString) -> Self {
        self.entity_id = Some(id.to_string());
        self
    }
    pub fn farm(mut self, farm_id: Option<i32>) -> Self {
        self.farm_id = farm_id;
        self
    }
    pub fn detail(mut self, detail: Value) -> Self {
        self.detail = detail;
        self
    }
    pub fn request(mut self, request_id: Option<String>) -> Self {
        self.request_id = request_id;
        self
    }
}

pub fn record_audit(conn: &mut PgConnection, entry: NewAudit) -> Result<(), AppException> {
    diesel::insert_into(audit_logs::table)
        .values(&entry)
        .execute(conn)?;
    Ok(())
}

pub struct AuditServiceImpl {
    pool: DbPool,
}

impl AuditServiceImpl {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

impl AuditServiceTrait for AuditServiceImpl {
    async fn list(&self, q: AuditQuery) -> Result<Page<AuditLogDto>, AppException> {
        let limit = q.limit.unwrap_or(50).clamp(1, 200);
        let offset = q.offset.unwrap_or(0).max(0);
        db::run(&self.pool, move |conn| {
            let mut query = audit_logs::table.into_boxed();
            let mut count = audit_logs::table.into_boxed();
            if let Some(f) = q.farm_id {
                query = query.filter(audit_logs::farm_id.eq(f));
                count = count.filter(audit_logs::farm_id.eq(f));
            }
            if let Some(a) = q.actor_user_id {
                query = query.filter(audit_logs::actor_user_id.eq(a));
                count = count.filter(audit_logs::actor_user_id.eq(a));
            }
            let total: i64 = count.count().get_result(conn)?;
            let items = query
                .order(audit_logs::id.desc())
                .limit(limit)
                .offset(offset)
                .select(AuditRow::as_select())
                .load(conn)?
                .into_iter()
                .map(AuditLogDto::from)
                .collect();
            Ok(Page {
                items,
                total,
                limit,
                offset,
            })
        })
        .await
    }
}
