use crate::services::inventory_service::InventoryServiceTrait;
use diesel::prelude::*;
use serde_json::json;

use crate::constants::FarmAction;
use crate::constants::Status;
use crate::exceptions::AppException;
use crate::models::database::stock;
use crate::models::database::{NewAudit, NewStock, StockChanges, StockRow};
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
            authorize(conn, &actor, farm_id, FarmAction::View)?;
            let base = || {
                let mut q = stock::table
                    .filter(stock::farm_id.eq(farm_id))
                    .filter(stock::status.eq(Status::Active.code()))
                    .into_boxed();
                if let Some(s) = &page.search {
                    q = q.filter(stock::name.ilike(format!("%{}%", escape_like(s))));
                }
                q
            };
            let total: i64 = base().count().get_result(conn)?;
            let items = base()
                .order(stock::id.desc())
                .limit(page.limit)
                .offset(page.offset)
                .select(StockRow::as_select())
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
                authorize(conn, &actor, farm_id, FarmAction::ManageInventory)?;
                let row: StockRow = diesel::insert_into(stock::table)
                    .values(NewStock {
                        name: &req.name,
                        quantity: req.quantity,
                        location: &req.location,
                        cost: req.cost.clone(),
                        selling_price: req.selling_price.clone(),
                        user_id: actor.id,
                        created_by: Some(actor.id),
                        farm_id: Some(farm_id),
                    })
                    .returning(StockRow::as_returning())
                    .get_result(conn)?;
                record_audit(
                    conn,
                    NewAudit::new(Some(actor.id), "inventory.create", "stock")
                        .entity(row.id)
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
                authorize(conn, &actor, farm_id, FarmAction::ManageInventory)?;
                let changes = StockChanges {
                    name: req.name,
                    quantity: req.quantity,
                    location: req.location,
                    cost: req.cost,
                    selling_price: req.selling_price,
                    updated_by: Some(actor.id),
                    updated_at: Some(chrono::Utc::now().timestamp()),
                };
                let row: StockRow = diesel::update(
                    stock::table
                        .filter(stock::id.eq(item_id))
                        .filter(stock::farm_id.eq(farm_id))
                        .filter(stock::status.eq(Status::Active.code())),
                )
                .set(&changes)
                .returning(StockRow::as_returning())
                .get_result(conn)
                .optional()?
                .ok_or(AppException::NotFound("inventory item"))?;
                record_audit(
                    conn,
                    NewAudit::new(Some(actor.id), "inventory.update", "stock")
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
                authorize(conn, &actor, farm_id, FarmAction::ManageInventory)?;
                let deleted: Option<StockRow> = diesel::delete(
                    stock::table
                        .filter(stock::id.eq(item_id))
                        .filter(stock::farm_id.eq(farm_id)),
                )
                .returning(StockRow::as_returning())
                .get_result(conn)
                .optional()?;
                let deleted = deleted.ok_or(AppException::NotFound("inventory item"))?;
                record_audit(
                    conn,
                    NewAudit::new(Some(actor.id), "inventory.delete", "stock")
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
