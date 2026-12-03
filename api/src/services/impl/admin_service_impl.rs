//! Platform-admin operations (global `ADMIN` role): worker accounts and the admin dashboard.

use crate::services::admin_service::AdminServiceTrait;
use diesel::prelude::*;
use serde_json::json;

use crate::constants::PasswordAlgorithm;
use crate::constants::Status;
use crate::constants::{FarmRole, GlobalRole};
use crate::exceptions::AppException;
use crate::models::database::{farm_memberships, farms, jobs, role, user, user_role, worker};
use crate::models::database::{
    NewAudit, NewMembership, NewUser, NewUserRole, NewWorker, WorkerRow,
};
use crate::models::{AdminDashboardDto, AdminWorkerDto, CountByLabel, UserSummaryDto, ValidWorker};
use crate::services::record_audit;
use crate::services::{find_by_identifier, insert_user_with_role};
use crate::utils::db::{self, DbPool};
use crate::utils::password::hash_password;
use crate::utils::validate::{self, validate_password};
use crate::utils::AuthUser;
use crate::utils::{Page, ValidPage};

pub struct AdminServiceImpl {
    pool: DbPool,
    algorithm: PasswordAlgorithm,
}

type WorkerJoin = (WorkerRow, (i32, String, String, Option<String>));

fn to_dto((w, (id, username, name, email)): WorkerJoin) -> AdminWorkerDto {
    AdminWorkerDto {
        id: w.id,
        farm: w.farm,
        role: w.role,
        farm_id: w.farm_id,
        status: w.status,
        created_at: w.created_at,
        user: UserSummaryDto {
            id,
            username,
            name,
            email,
        },
    }
}

impl AdminServiceImpl {
    pub fn new(pool: DbPool, algorithm: PasswordAlgorithm) -> Self {
        Self { pool, algorithm }
    }
}

impl AdminServiceTrait for AdminServiceImpl {
    async fn list_workers(
        &self,
        actor: AuthUser,
        page: ValidPage,
    ) -> Result<Page<AdminWorkerDto>, AppException> {
        actor.require_admin()?;
        db::run(&self.pool, move |conn| {
            let base = || {
                let mut q = worker::table
                    .inner_join(user::table)
                    .filter(worker::status.eq(Status::Active.code()))
                    .into_boxed();
                if let Some(s) = &page.search {
                    let pattern = format!("%{}%", crate::services::escape_like(s));
                    q = q.filter(
                        user::name
                            .ilike(pattern.clone())
                            .or(user::username.ilike(pattern)),
                    );
                }
                q
            };
            let total: i64 = base().count().get_result(conn)?;
            let rows: Vec<WorkerJoin> = base()
                .order(worker::created_at.desc())
                .limit(page.limit)
                .offset(page.offset)
                .select((
                    WorkerRow::as_select(),
                    (user::id, user::username, user::name, user::email),
                ))
                .load(conn)?;
            Ok(Page {
                items: rows.into_iter().map(to_dto).collect(),
                total,
                limit: page.limit,
                offset: page.offset,
            })
        })
        .await
    }

    async fn create_worker(
        &self,
        actor: AuthUser,
        req: ValidWorker,
        request_id: Option<String>,
    ) -> Result<AdminWorkerDto, AppException> {
        actor.require_admin()?;
        let algorithm = self.algorithm;
        let password = req.password.clone();
        let hash = tokio::task::spawn_blocking(move || hash_password(&password, algorithm))
            .await
            .map_err(|e| AppException::Internal(e.to_string()))??;
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                if find_by_identifier(conn, &req.username)?.is_some()
                    || match &req.email {
                        Some(e) => find_by_identifier(conn, e)?.is_some(),
                        None => false,
                    }
                {
                    return Err(AppException::Conflict(
                        "an account with this email or username already exists".into(),
                    ));
                }
                if let Some(farm_id) = req.farm_id {
                    let exists: i64 = farms::table
                        .filter(farms::id.eq(farm_id))
                        .filter(farms::status.eq(Status::Active.code()))
                        .count()
                        .get_result(conn)?;
                    if exists == 0 {
                        return Err(AppException::NotFound("farm"));
                    }
                }
                let user_id = insert_user_with_role(
                    conn,
                    NewUser {
                        username: &req.username,
                        email: req.email.as_deref(),
                        name: &req.name,
                        password: &hash,
                        parent_user_id: Some(actor.id),
                        status: Status::Active.code(),
                        created_by: Some(actor.id),
                    },
                    GlobalRole::Worker,
                    Some(actor.id),
                )?;
                let w: WorkerRow = diesel::insert_into(worker::table)
                    .values(NewWorker {
                        user_id,
                        farm: req.farm.as_deref(),
                        role: req.role.as_deref(),
                        created_by: Some(actor.id),
                        farm_id: req.farm_id,
                    })
                    .returning(WorkerRow::as_returning())
                    .get_result(conn)?;
                if let Some(farm_id) = req.farm_id {
                    diesel::insert_into(farm_memberships::table)
                        .values(NewMembership {
                            farm_id,
                            user_id,
                            role: FarmRole::FieldWorker.as_str(),
                            created_by: Some(actor.id),
                        })
                        .on_conflict_do_nothing()
                        .execute(conn)?;
                }
                record_audit(
                    conn,
                    NewAudit::new(Some(actor.id), "admin.worker_create", "worker")
                        .entity(w.id)
                        .farm(req.farm_id)
                        .detail(json!({ "user_id": user_id, "username": req.username }))
                        .request(request_id),
                )?;
                Ok(to_dto((
                    w,
                    (
                        user_id,
                        req.username.clone(),
                        req.name.clone(),
                        req.email.clone(),
                    ),
                )))
            })
        })
        .await
    }

    /// Soft-deletes the worker record and deactivates the account (legacy behaviour),
    /// and removes the user's farm memberships.
    async fn delete_worker(
        &self,
        actor: AuthUser,
        worker_id: i32,
        request_id: Option<String>,
    ) -> Result<(), AppException> {
        actor.require_admin()?;
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                let user_id: i32 = diesel::update(
                    worker::table
                        .filter(worker::id.eq(worker_id))
                        .filter(worker::status.eq(Status::Active.code())),
                )
                .set((
                    worker::status.eq(Status::Inactive.code()),
                    worker::updated_by.eq(actor.id),
                    worker::updated_at.eq(chrono::Utc::now().timestamp()),
                ))
                .returning(worker::user_id)
                .get_result(conn)
                .optional()?
                .ok_or(AppException::NotFound("worker"))?;
                diesel::update(user::table.find(user_id))
                    .set((
                        user::status.eq(Status::Inactive.code()),
                        user::token_version.eq(user::token_version + 1),
                    ))
                    .execute(conn)?;
                diesel::delete(
                    farm_memberships::table.filter(farm_memberships::user_id.eq(user_id)),
                )
                .execute(conn)?;
                record_audit(
                    conn,
                    NewAudit::new(Some(actor.id), "admin.worker_delete", "worker")
                        .entity(worker_id)
                        .detail(json!({ "user_id": user_id }))
                        .request(request_id),
                )
            })
        })
        .await
    }

    async fn dashboard(&self, actor: AuthUser) -> Result<AdminDashboardDto, AppException> {
        actor.require_admin()?;
        db::run(&self.pool, move |conn| {
            #[derive(QueryableByName)]
            struct Value {
                #[diesel(sql_type = diesel::sql_types::Text)]
                value: String,
            }
            let total_users: i64 = user::table.count().get_result(conn)?;
            let total_farms: i64 = farms::table
                .filter(farms::status.eq(Status::Active.code()))
                .count()
                .get_result(conn)?;
            let value: Value = diesel::sql_query(
                "SELECT round(coalesce(sum(selling_price * quantity), 0), 2)::text AS value FROM stock WHERE status = 1",
            )
            .get_result(conn)?;
            let roles: Vec<(String, i64)> = role::table
                .left_join(user_role::table)
                .group_by(role::name)
                .select((role::name, diesel::dsl::count(user_role::user_id.nullable())))
                .order(role::name.asc())
                .load(conn)?;
            let job_counts: Vec<(String, i64)> = jobs::table
                .group_by(jobs::status)
                .select((jobs::status, diesel::dsl::count_star()))
                .order(jobs::status.asc())
                .load(conn)?;
            let to_labels = |v: Vec<(String, i64)>| {
                v.into_iter()
                    .map(|(label, count)| CountByLabel { label, count })
                    .collect()
            };
            Ok(AdminDashboardDto {
                total_users,
                total_farms,
                total_inventory_value: value.value,
                role_distribution: to_labels(roles),
                jobs_by_status: to_labels(job_counts),
            })
        })
        .await
    }

    async fn bootstrap_admin(
        &self,
        username: &str,
        email: Option<&str>,
        password: &str,
    ) -> Result<i32, AppException> {
        let username = validate::username(username)?;
        let email = email.map(validate::email).transpose()?;
        validate_password(password)?;
        let hash = hash_password(password, self.algorithm)?;
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                let id = match find_by_identifier(conn, &username)? {
                    Some(existing) => {
                        diesel::update(user::table.find(existing.id))
                            .set((
                                user::password.eq(&hash),
                                user::status.eq(Status::Active.code()),
                            ))
                            .execute(conn)?;
                        existing.id
                    }
                    None => insert_user_with_role(
                        conn,
                        NewUser {
                            username: &username,
                            email: email.as_deref(),
                            name: &username,
                            password: &hash,
                            parent_user_id: None,
                            status: Status::Active.code(),
                            created_by: None,
                        },
                        GlobalRole::Admin,
                        None,
                    )?,
                };
                let admin_role: i32 = role::table
                    .filter(role::name.eq(GlobalRole::Admin.as_str()))
                    .select(role::id)
                    .first(conn)?;
                diesel::insert_into(user_role::table)
                    .values(NewUserRole {
                        user_id: id,
                        role_id: admin_role,
                        status: Status::Active.code(),
                        created_by: None,
                    })
                    .on_conflict_do_nothing()
                    .execute(conn)?;
                record_audit(
                    conn,
                    NewAudit::new(None, "admin.bootstrap", "user").entity(id),
                )?;
                Ok(id)
            })
        })
        .await
    }
}
