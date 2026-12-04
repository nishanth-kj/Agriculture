use crate::services::notification_service::NotificationServiceTrait;
use diesel::prelude::*;

use crate::exceptions::AppException;
use crate::models::database::notifications;
use crate::models::database::Notification;
use crate::models::NotificationDto;
use crate::utils::db::{self, DbPool};
use crate::utils::AuthUser;
use crate::utils::{Page, ValidPage};

pub struct NotificationServiceImpl {
    pool: DbPool,
}

impl NotificationServiceImpl {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

impl NotificationServiceTrait for NotificationServiceImpl {
    async fn list(
        &self,
        actor: AuthUser,
        page: ValidPage,
    ) -> Result<Page<NotificationDto>, AppException> {
        db::run(&self.pool, move |conn| {
            let base = || notifications::table.filter(notifications::user_id.eq(actor.id));
            let total: i64 = base().count().get_result(conn)?;
            let items = base()
                .order(notifications::notifications_id.desc())
                .limit(page.limit)
                .offset(page.offset)
                .select(Notification::as_select())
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

    async fn mark_read(&self, actor: AuthUser, id: i64) -> Result<NotificationDto, AppException> {
        db::run(&self.pool, move |conn| {
            diesel::update(
                notifications::table
                    .filter(notifications::notifications_id.eq(id))
                    .filter(notifications::user_id.eq(actor.id)),
            )
            .set(notifications::read_at.eq(Some(chrono::Utc::now())))
            .returning(Notification::as_returning())
            .get_result(conn)
            .optional()?
            .map(NotificationDto::from)
            .ok_or(AppException::NotFound("notification"))
        })
        .await
    }
}
