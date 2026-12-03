//! Append-only audit log (ADR-0002). Writes happen inside the same transaction as the
//! change they describe, so an audited change cannot commit without its audit row.

use crate::services::audit_service::AuditServiceTrait;
use diesel::prelude::*;
use diesel::PgConnection;

use crate::exceptions::AppException;
use crate::models::database::audit_logs;
use crate::models::database::AuditLog;
use crate::models::{AuditLogDto, AuditQuery};
use crate::utils::db::{self, DbPool};
use crate::utils::Page;

pub fn record_audit(conn: &mut PgConnection, entry: AuditLog) -> Result<(), AppException> {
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
                .order(audit_logs::audit_logs_id.desc())
                .limit(limit)
                .offset(offset)
                .select(AuditLog::as_select())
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
