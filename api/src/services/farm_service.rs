use diesel::prelude::*;
use diesel::PgConnection;
use serde_json::json;

use crate::constants::Status;
use crate::constants::{FarmAction, FarmRole, JobStatus};
use crate::exceptions::AppException;
use crate::models::database::{farm_memberships, farms, jobs, soil_data, user};
use crate::models::database::{FarmRow, MembershipRow, NewAudit, NewFarm, NewMembership};
use crate::models::{
    AddMemberRequest, FarmDashboardDto, FarmDto, MemberDto, ValidFarm, ValidFarmUpdate,
};
use crate::services::audit_service;
use crate::services::auth_service::find_by_identifier;
use crate::utils::auth_user::farm_action_allowed;
use crate::utils::db::{self, DbPool};
use crate::utils::AuthUser;

/// Authorizes `actor` for `action` on `farm_id`.
///
/// * Platform admins pass every check (and get `None` as their farm role unless they are
///   also members).
/// * Non-members get `404 farm not found`, so farm ids cannot be probed.
/// * Members whose role does not allow the action get `403`.
pub fn authorize(
    conn: &mut PgConnection,
    actor: &AuthUser,
    farm_id: i32,
    action: FarmAction,
) -> Result<Option<FarmRole>, AppException> {
    let row: Option<(i32, Option<String>)> = farms::table
        .left_join(
            farm_memberships::table.on(farm_memberships::farm_id
                .eq(farms::id)
                .and(farm_memberships::user_id.eq(actor.id))
                .and(farm_memberships::status.eq(Status::Active.code()))),
        )
        .filter(farms::id.eq(farm_id))
        .filter(farms::status.eq(Status::Active.code()))
        .select((farms::id, farm_memberships::role.nullable()))
        .first(conn)
        .optional()?;
    let Some((_, role)) = row else {
        return Err(AppException::NotFound("farm"));
    };
    let role = role.as_deref().and_then(FarmRole::from_value);
    if actor.is_admin() {
        return Ok(role);
    }
    match role {
        None => Err(AppException::NotFound("farm")),
        Some(r) if farm_action_allowed(r, action) => Ok(Some(r)),
        Some(_) => Err(AppException::Forbidden),
    }
}

pub struct FarmService {
    pool: DbPool,
}

impl FarmService {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &DbPool {
        &self.pool
    }

    /// Farms the caller belongs to (admins: every active farm).
    pub async fn list(&self, actor: AuthUser) -> Result<Vec<FarmDto>, AppException> {
        db::run(&self.pool, move |conn| {
            let rows: Vec<(FarmRow, Option<String>)> = farms::table
                .left_join(
                    farm_memberships::table.on(farm_memberships::farm_id
                        .eq(farms::id)
                        .and(farm_memberships::user_id.eq(actor.id))
                        .and(farm_memberships::status.eq(Status::Active.code()))),
                )
                .filter(farms::status.eq(Status::Active.code()))
                .filter(
                    farm_memberships::user_id
                        .is_not_null()
                        .or(diesel::dsl::sql::<diesel::sql_types::Bool>(
                            if actor.is_admin() { "TRUE" } else { "FALSE" },
                        )),
                )
                .order(farms::id.asc())
                .limit(500)
                .select((FarmRow::as_select(), farm_memberships::role.nullable()))
                .load(conn)?;
            Ok(rows
                .into_iter()
                .map(|(f, r)| FarmDto::from_row(f, r.as_deref().and_then(FarmRole::from_value)))
                .collect())
        })
        .await
    }

    pub async fn create(
        &self,
        actor: AuthUser,
        req: ValidFarm,
        request_id: Option<String>,
    ) -> Result<FarmDto, AppException> {
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                let row: FarmRow = diesel::insert_into(farms::table)
                    .values(NewFarm {
                        name: &req.name,
                        location: req.location.as_deref(),
                        area_hectares: req.area_hectares,
                        owner_user_id: actor.id,
                    })
                    .returning(FarmRow::as_returning())
                    .get_result(conn)?;
                diesel::insert_into(farm_memberships::table)
                    .values(NewMembership {
                        farm_id: row.id,
                        user_id: actor.id,
                        role: FarmRole::FarmOwner.as_str(),
                        created_by: Some(actor.id),
                    })
                    .execute(conn)?;
                audit_service::record(
                    conn,
                    NewAudit::new(Some(actor.id), "farm.create", "farm")
                        .entity(row.id)
                        .farm(Some(row.id))
                        .detail(json!({ "name": row.name }))
                        .request(request_id),
                )?;
                Ok(FarmDto::from_row(row, Some(FarmRole::FarmOwner)))
            })
        })
        .await
    }

    pub async fn get(&self, actor: AuthUser, farm_id: i32) -> Result<FarmDto, AppException> {
        db::run(&self.pool, move |conn| {
            let role = authorize(conn, &actor, farm_id, FarmAction::View)?;
            let row: FarmRow = farms::table
                .find(farm_id)
                .select(FarmRow::as_select())
                .first(conn)?;
            Ok(FarmDto::from_row(row, role))
        })
        .await
    }

    pub async fn update(
        &self,
        actor: AuthUser,
        farm_id: i32,
        req: ValidFarmUpdate,
        request_id: Option<String>,
    ) -> Result<FarmDto, AppException> {
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                let role = authorize(conn, &actor, farm_id, FarmAction::EditFarm)?;
                let now = chrono::Utc::now();
                if let Some(n) = &req.name {
                    diesel::update(farms::table.find(farm_id))
                        .set(farms::name.eq(n))
                        .execute(conn)?;
                }
                if let Some(l) = &req.location {
                    diesel::update(farms::table.find(farm_id))
                        .set(farms::location.eq(l))
                        .execute(conn)?;
                }
                if let Some(a) = req.area_hectares {
                    diesel::update(farms::table.find(farm_id))
                        .set(farms::area_hectares.eq(a))
                        .execute(conn)?;
                }
                let row: FarmRow = diesel::update(farms::table.find(farm_id))
                    .set(farms::updated_at.eq(now))
                    .returning(FarmRow::as_returning())
                    .get_result(conn)?;
                audit_service::record(
                    conn,
                    NewAudit::new(Some(actor.id), "farm.update", "farm")
                        .entity(farm_id)
                        .farm(Some(farm_id))
                        .request(request_id),
                )?;
                Ok(FarmDto::from_row(row, role))
            })
        })
        .await
    }

    /// Soft delete: the farm and its data stay for audit, but it disappears from every list.
    pub async fn archive(
        &self,
        actor: AuthUser,
        farm_id: i32,
        request_id: Option<String>,
    ) -> Result<(), AppException> {
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                authorize(conn, &actor, farm_id, FarmAction::ManageMembers)?;
                diesel::update(farms::table.find(farm_id))
                    .set((
                        farms::status.eq(Status::Inactive.code()),
                        farms::updated_at.eq(chrono::Utc::now()),
                    ))
                    .execute(conn)?;
                audit_service::record(
                    conn,
                    NewAudit::new(Some(actor.id), "farm.archive", "farm")
                        .entity(farm_id)
                        .farm(Some(farm_id))
                        .request(request_id),
                )
            })
        })
        .await
    }

    pub async fn members(
        &self,
        actor: AuthUser,
        farm_id: i32,
    ) -> Result<Vec<MemberDto>, AppException> {
        db::run(&self.pool, move |conn| {
            authorize(conn, &actor, farm_id, FarmAction::View)?;
            let rows: Vec<(MembershipRow, String, String)> = farm_memberships::table
                .inner_join(user::table)
                .filter(farm_memberships::farm_id.eq(farm_id))
                .filter(farm_memberships::status.eq(Status::Active.code()))
                .order(farm_memberships::created_at.asc())
                .select((MembershipRow::as_select(), user::username, user::name))
                .load(conn)?;
            Ok(rows
                .into_iter()
                .filter_map(|(m, username, name)| {
                    FarmRole::from_value(&m.role).map(|role| MemberDto {
                        user_id: m.user_id,
                        username,
                        name,
                        role,
                        joined_at: m.created_at,
                    })
                })
                .collect())
        })
        .await
    }

    /// Adds (or changes the role of) a member. Only owners may do this.
    pub async fn add_member(
        &self,
        actor: AuthUser,
        farm_id: i32,
        req: AddMemberRequest,
        request_id: Option<String>,
    ) -> Result<MemberDto, AppException> {
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                authorize(conn, &actor, farm_id, FarmAction::ManageMembers)?;
                let target = find_by_identifier(conn, req.identifier.trim())?
                    .filter(|u| u.status == Status::Active.code())
                    .ok_or(AppException::NotFound("user"))?;
                if target.id == actor.id && req.role != FarmRole::FarmOwner {
                    ensure_other_owner(conn, farm_id, actor.id)?;
                }
                let row: MembershipRow = diesel::insert_into(farm_memberships::table)
                    .values(NewMembership {
                        farm_id,
                        user_id: target.id,
                        role: req.role.as_str(),
                        created_by: Some(actor.id),
                    })
                    .on_conflict((farm_memberships::farm_id, farm_memberships::user_id))
                    .do_update()
                    .set((
                        farm_memberships::role.eq(req.role.as_str()),
                        farm_memberships::status.eq(Status::Active.code()),
                    ))
                    .returning(MembershipRow::as_returning())
                    .get_result(conn)?;
                audit_service::record(
                    conn,
                    NewAudit::new(Some(actor.id), "farm.member_set", "farm_membership")
                        .entity(target.id)
                        .farm(Some(farm_id))
                        .detail(json!({ "role": req.role.as_str() }))
                        .request(request_id),
                )?;
                Ok(MemberDto {
                    user_id: target.id,
                    username: target.username,
                    name: target.name,
                    role: req.role,
                    joined_at: row.created_at,
                })
            })
        })
        .await
    }

    pub async fn remove_member(
        &self,
        actor: AuthUser,
        farm_id: i32,
        member_id: i32,
        request_id: Option<String>,
    ) -> Result<(), AppException> {
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                // Members may always leave; removing others needs ManageMembers.
                if member_id != actor.id {
                    authorize(conn, &actor, farm_id, FarmAction::ManageMembers)?;
                } else {
                    authorize(conn, &actor, farm_id, FarmAction::View)?;
                }
                let role: Option<String> = farm_memberships::table
                    .find((farm_id, member_id))
                    .filter(farm_memberships::status.eq(Status::Active.code()))
                    .select(farm_memberships::role)
                    .first(conn)
                    .optional()?;
                let role = role.ok_or(AppException::NotFound("member"))?;
                if role == FarmRole::FarmOwner.as_str() {
                    ensure_other_owner(conn, farm_id, member_id)?;
                }
                diesel::delete(farm_memberships::table.find((farm_id, member_id))).execute(conn)?;
                audit_service::record(
                    conn,
                    NewAudit::new(Some(actor.id), "farm.member_remove", "farm_membership")
                        .entity(member_id)
                        .farm(Some(farm_id))
                        .request(request_id),
                )
            })
        })
        .await
    }

    pub async fn dashboard(
        &self,
        actor: AuthUser,
        farm_id: i32,
    ) -> Result<FarmDashboardDto, AppException> {
        db::run(&self.pool, move |conn| {
            authorize(conn, &actor, farm_id, FarmAction::View)?;
            farm_dashboard(conn, farm_id)
        })
        .await
    }
}

fn ensure_other_owner(
    conn: &mut PgConnection,
    farm_id: i32,
    except: i32,
) -> Result<(), AppException> {
    let others: i64 = farm_memberships::table
        .filter(farm_memberships::farm_id.eq(farm_id))
        .filter(farm_memberships::role.eq(FarmRole::FarmOwner.as_str()))
        .filter(farm_memberships::status.eq(Status::Active.code()))
        .filter(farm_memberships::user_id.ne(except))
        .count()
        .get_result(conn)?;
    if others == 0 {
        Err(AppException::Conflict(
            "a farm must keep at least one owner".into(),
        ))
    } else {
        Ok(())
    }
}

#[derive(QueryableByName)]
struct InventoryTotals {
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    items: i64,
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    units: i64,
    #[diesel(sql_type = diesel::sql_types::Text)]
    revenue: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    cost: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    profit: String,
}

fn farm_dashboard(conn: &mut PgConnection, farm_id: i32) -> Result<FarmDashboardDto, AppException> {
    let totals: InventoryTotals = diesel::sql_query(
        "SELECT count(*) AS items,
                coalesce(sum(quantity), 0)::bigint AS units,
                round(coalesce(sum(selling_price * quantity), 0), 2)::text AS revenue,
                round(coalesce(sum(cost * quantity), 0), 2)::text AS cost,
                round(coalesce(sum((selling_price - cost) * quantity), 0), 2)::text AS profit
         FROM stock WHERE farm_id = $1 AND status = 1",
    )
    .bind::<diesel::sql_types::Integer, _>(farm_id)
    .get_result(conn)?;
    let members: i64 = farm_memberships::table
        .filter(farm_memberships::farm_id.eq(farm_id))
        .filter(farm_memberships::status.eq(Status::Active.code()))
        .count()
        .get_result(conn)?;
    let latest_soil_fertility: Option<String> = soil_data::table
        .filter(soil_data::farm_id.eq(farm_id))
        .filter(soil_data::status.eq(Status::Active.code()))
        .order(soil_data::created_at.desc())
        .select(soil_data::fertility_class)
        .first(conn)
        .optional()?;
    let pending_jobs: i64 = jobs::table
        .filter(jobs::farm_id.eq(farm_id))
        .filter(jobs::status.eq_any([JobStatus::Pending.value(), JobStatus::Running.value()]))
        .count()
        .get_result(conn)?;
    Ok(FarmDashboardDto {
        farm_id,
        inventory_items: totals.items,
        inventory_units: totals.units,
        inventory_revenue: totals.revenue,
        inventory_cost: totals.cost,
        inventory_profit: totals.profit,
        members,
        latest_soil_fertility,
        pending_jobs,
    })
}
