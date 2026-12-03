use diesel::prelude::*;

use crate::models::dtos::{NotificationDto, Page, ValidPage};
use crate::models::entities::notifications;
use crate::models::entities::NotificationRow;
use crate::utils::db::{self, DbPool};
use crate::utils::AppError;
use crate::utils::AuthUser;

pub struct NotificationService {
    pool: DbPool,
}

impl NotificationService {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    pub async fn list(
        &self,
        actor: AuthUser,
        page: ValidPage,
    ) -> Result<Page<NotificationDto>, AppError> {
        db::run(&self.pool, move |conn| {
            let base = || notifications::table.filter(notifications::user_id.eq(actor.id));
            let total: i64 = base().count().get_result(conn)?;
            let items = base()
                .order(notifications::id.desc())
                .limit(page.limit)
                .offset(page.offset)
                .select(NotificationRow::as_select())
                .load(conn)?
                .into_iter()
                .map(NotificationDto::from)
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

    pub async fn mark_read(&self, actor: AuthUser, id: i64) -> Result<NotificationDto, AppError> {
        db::run(&self.pool, move |conn| {
            diesel::update(
                notifications::table
                    .filter(notifications::id.eq(id))
                    .filter(notifications::user_id.eq(actor.id)),
            )
            .set(notifications::read_at.eq(Some(chrono::Utc::now())))
            .returning(NotificationRow::as_returning())
            .get_result(conn)
            .optional()?
            .map(NotificationDto::from)
            .ok_or(AppError::NotFound("notification"))
        })
        .await
    }
}
