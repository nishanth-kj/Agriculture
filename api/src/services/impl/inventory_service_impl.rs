use crate::services::inventory_service::InventoryServiceTrait;
use diesel::prelude::*;
use serde_json::json;

use crate::constants::FarmAction;
use crate::constants::Status;
use crate::exceptions::AppException;
use crate::models::database::stock;
use crate::models::database::{AuditLog, Stock};
use crate::models::{InventoryItemDto, ValidInventory, ValidInventoryUpdate};
use crate::services::authorize;
use crate::services::record_audit;
use crate::utils::db::{self, DbPool};
use crate::utils::AuthUser;
use crate::utils::{Page, ValidPage};

/// Farm inventory (`stock` table). Every query filters on `farm_id` after authorization,
/// so an item id from another farm behaves exactly like a missing one.
pub struct InventoryServiceImpl {
    pool: DbPool,
}

impl InventoryServiceImpl {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

impl InventoryServiceTrait for InventoryServiceImpl {
    async fn list(
        &self,
        actor: AuthUser,
        farm_id: i32,
        page: ValidPage,
    ) -> Result<Page<InventoryItemDto>, AppException> {
        db::run(&self.pool, move |conn| {
            authorize(conn, &actor, farm_id, FarmAction::VIEW)?;
            let base = || {
                let mut q = stock::table
                    .filter(stock::farm_id.eq(farm_id))
                    .filter(stock::status.eq(Status::ACTIVE.code()))
                    .into_boxed();
                if let Some(s) = &page.search {
                    q = q.filter(stock::name.ilike(format!("%{}%", escape_like(s))));
                }
                q
            };
            let total: i64 = base().count().get_result(conn)?;
            let items = base()
                .order(stock::stock_id.desc())
                .limit(page.limit)
                .offset(page.offset)
                .select(Stock::as_select())
                .load(conn)?
                .into_iter()
                .map(InventoryItemDto::from)
                .collect();
            Ok(Page {
                items,
                total,
                limit: page.limit,
                offset: page.offset,
            })
        })
        .await
    }

    async fn create(
        &self,
        actor: AuthUser,
        farm_id: i32,
        req: ValidInventory,
        request_id: Option<String>,
    ) -> Result<InventoryItemDto, AppException> {
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                authorize(conn, &actor, farm_id, FarmAction::MANAGE_INVENTORY)?;
                let row = Stock::create(
                    conn,
                    &Stock {
                        name: req.name.clone(),
                        quantity: req.quantity,
                        location: req.location.clone(),
                        cost: req.cost.clone(),
                        selling_price: req.selling_price.clone(),
                        user_id: actor.id,
                        created_by: Some(actor.id),
                        farm_id: Some(farm_id),
                        ..Default::default()
                    },
                )?;
                record_audit(
                    conn,
                    AuditLog::new(Some(actor.id), "inventory.create", "stock")
                        .entity(row.stock_id)
                        .farm(Some(farm_id))
                        .detail(json!({ "name": row.name, "quantity": row.quantity }))
                        .request(request_id),
                )?;
                Ok(row.into())
            })
        })
        .await
    }

    async fn update(
        &self,
        actor: AuthUser,
        farm_id: i32,
        item_id: i32,
        req: ValidInventoryUpdate,
        request_id: Option<String>,
    ) -> Result<InventoryItemDto, AppException> {
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                authorize(conn, &actor, farm_id, FarmAction::MANAGE_INVENTORY)?;
                let mut row = Stock::find_on_farm(conn, item_id, farm_id)?
                    .ok_or(AppException::NotFound("inventory item"))?;
                if let Some(name) = req.name {
                    row.name = name;
                }
                if let Some(quantity) = req.quantity {
                    row.quantity = quantity;
                }
                if let Some(location) = req.location {
                    row.location = location;
                }
                if let Some(cost) = req.cost {
                    row.cost = cost;
                }
                if let Some(selling_price) = req.selling_price {
                    row.selling_price = selling_price;
                }
                row.updated_by = Some(actor.id);
                row.updated_at = chrono::Utc::now().timestamp();
                let row = Stock::update(conn, &row)?;
                record_audit(
                    conn,
                    AuditLog::new(Some(actor.id), "inventory.update", "stock")
                        .entity(item_id)
                        .farm(Some(farm_id))
                        .request(request_id),
                )?;
                Ok(row.into())
            })
        })
        .await
    }

    /// Hard delete, matching the legacy endpoint; the audit log keeps the record of it.
    async fn delete(
        &self,
        actor: AuthUser,
        farm_id: i32,
        item_id: i32,
        request_id: Option<String>,
    ) -> Result<(), AppException> {
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                authorize(conn, &actor, farm_id, FarmAction::MANAGE_INVENTORY)?;
                let deleted: Option<Stock> = diesel::delete(
                    stock::table
                        .filter(stock::stock_id.eq(item_id))
                        .filter(stock::farm_id.eq(farm_id)),
                )
                .returning(Stock::as_returning())
                .get_result(conn)
                .optional()?;
                let deleted = deleted.ok_or(AppException::NotFound("inventory item"))?;
                record_audit(
                    conn,
                    AuditLog::new(Some(actor.id), "inventory.delete", "stock")
                        .entity(item_id)
                        .farm(Some(farm_id))
                        .detail(json!({ "name": deleted.name, "quantity": deleted.quantity }))
                        .request(request_id),
                )
            })
        })
        .await
    }
}

/// Escapes `%`, `_` and `\` so user input is matched literally by `ILIKE`.
pub fn escape_like(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

#[cfg(test)]
mod tests {
    use super::escape_like;

    #[test]
    fn like_wildcards_are_escaped() {
        assert_eq!(escape_like("50%_off\\"), "50\\%\\_off\\\\");
    }
}
