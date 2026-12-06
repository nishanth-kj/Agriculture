//! Platform-admin operations (global `ADMIN` role): worker accounts and the admin dashboard.

use crate::services::admin_service::AdminServiceTrait;
use diesel::prelude::*;
use serde_json::json;

use crate::constants::PasswordAlgorithm;
use crate::constants::Status;
use crate::constants::{FarmRole, GlobalRole, JobStatus};
use crate::exceptions::AppException;
use crate::models::database::{farm_memberships, farms, jobs, user, user_role, worker};
use crate::models::database::{AuditLog, FarmMembership, User, UserRole, Worker};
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

type WorkerJoin = (Worker, (i32, String, String, Option<String>));

fn to_dto((w, (id, username, name, email)): WorkerJoin) -> AdminWorkerDto {
    AdminWorkerDto {
        id: w.worker_id,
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
                    .filter(worker::status.eq(Status::ACTIVE.code()))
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
                    Worker::as_select(),
                    (user::user_id, user::username, user::name, user::email),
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
                        .filter(farms::farms_id.eq(farm_id))
                        .filter(farms::status.eq(Status::ACTIVE.code()))
                        .count()
                        .get_result(conn)?;
                    if exists == 0 {
                        return Err(AppException::NotFound("farm"));
                    }
                }
                let user_id = insert_user_with_role(
                    conn,
                    User {
                        username: req.username.clone(),
                        email: req.email.clone(),
                        name: req.name.clone(),
                        password: hash.clone(),
                        parent_user_id: Some(actor.id),
                        status: Status::ACTIVE.code(),
                        created_by: Some(actor.id),
                        ..Default::default()
                    },
                    GlobalRole::WORKER,
                    Some(actor.id),
                )?;
                let w = Worker::create(
                    conn,
                    &Worker {
                        user_id,
                        farm: req.farm.clone(),
                        role: req.role.clone(),
                        created_by: Some(actor.id),
                        farm_id: req.farm_id,
                        ..Default::default()
                    },
                )?;
                if let Some(farm_id) = req.farm_id {
                    diesel::insert_into(farm_memberships::table)
                        .values(FarmMembership {
                            farm_id,
                            user_id,
                            farm_role: FarmRole::FIELD_WORKER.code(),
                            created_by: Some(actor.id),
                            ..Default::default()
                        })
                        .on_conflict_do_nothing()
                        .execute(conn)?;
                }
                record_audit(
                    conn,
                    AuditLog::new(Some(actor.id), "admin.worker_create", "worker")
                        .entity(w.worker_id)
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
                        .filter(worker::worker_id.eq(worker_id))
                        .filter(worker::status.eq(Status::ACTIVE.code())),
                )
                .set((
                    worker::status.eq(Status::INACTIVE.code()),
                    worker::updated_by.eq(actor.id),
                    worker::updated_at.eq(chrono::Utc::now().timestamp()),
                ))
                .returning(worker::user_id)
                .get_result(conn)
                .optional()?
                .ok_or(AppException::NotFound("worker"))?;
                diesel::update(user::table.find(user_id))
                    .set((
                        user::status.eq(Status::INACTIVE.code()),
                        user::token_version.eq(user::token_version + 1),
                    ))
                    .execute(conn)?;
                diesel::delete(
                    farm_memberships::table.filter(farm_memberships::user_id.eq(user_id)),
                )
                .execute(conn)?;
                record_audit(
                    conn,
                    AuditLog::new(Some(actor.id), "admin.worker_delete", "worker")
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
                .filter(farms::status.eq(Status::ACTIVE.code()))
                .count()
                .get_result(conn)?;
            let value: Value = diesel::sql_query(
                "SELECT round(coalesce(sum(selling_price * quantity), 0), 2)::text AS value FROM stock WHERE status = 1",
            )
            .get_result(conn)?;
            let role_counts: Vec<(i32, i64)> = user_role::table
                .group_by(user_role::role_id)
                .select((user_role::role_id, diesel::dsl::count_star()))
                .load(conn)?;
            let roles: Vec<(String, i64)> = GlobalRole::ALL
                .iter()
                .map(|r| {
                    let n = role_counts
                        .iter()
                        .find(|(code, _)| *code == r.code())
                        .map_or(0, |(_, n)| *n);
                    (r.as_str().to_string(), n)
                })
                .collect();
            let job_counts: Vec<(String, i64)> = jobs::table
                .group_by(jobs::job_status)
                .select((jobs::job_status, diesel::dsl::count_star()))
                .order(jobs::job_status.asc())
                .load::<(i32, i64)>(conn)?
                .into_iter()
                .map(|(code, n)| (JobStatus::from_i32(code).value().to_string(), n))
                .collect();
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
                        diesel::update(user::table.find(existing.user_id))
                            .set((
                                user::password.eq(&hash),
                                user::status.eq(Status::ACTIVE.code()),
                            ))
                            .execute(conn)?;
                        existing.user_id
                    }
                    None => insert_user_with_role(
                        conn,
                        User {
                            username: username.clone(),
                            email: email.clone(),
                            name: username.clone(),
                            password: hash.clone(),
                            status: Status::ACTIVE.code(),
                            ..Default::default()
                        },
                        GlobalRole::ADMIN,
                        None,
                    )?,
                };
                UserRole::create(
                    conn,
                    &UserRole {
                        user_id: id,
                        role_id: GlobalRole::ADMIN.code(),
                        status: Status::ACTIVE.code(),
                        ..Default::default()
                    },
                )?;
                record_audit(
                    conn,
                    AuditLog::new(None, "admin.bootstrap", "user").entity(id),
                )?;
                Ok(id)
            })
        })
        .await
    }
}
