use diesel::prelude::*;
use diesel::PgConnection;
use serde_json::json;

use crate::config::AppConfig;
use crate::constants::PasswordAlgorithm;
use crate::constants::Status;
use crate::constants::{FarmRole, GlobalRole};
use crate::exceptions::AppException;
use crate::models::database::{farm_memberships, farms, role, user, user_role};
use crate::models::database::{NewAudit, NewFarm, NewMembership, NewUser, NewUserRole, UserRow};
use crate::models::{
    ChangePasswordRequest, FarmMembershipSummary, MeDto, UpdateProfileRequest, ValidRegister,
};
use crate::services::audit_service;
use crate::utils::db::{self, DbPool};
use crate::utils::jwt::JwtKeys;
use crate::utils::password::{dummy_verify, hash_password, verify_password, Verified};
use crate::utils::validate;
use crate::utils::validate::validate_password;
use crate::utils::{AuthUser, RateLimiter};

pub struct AuthOutcome {
    pub token: String,
    pub user: MeDto,
}

/// Authentication: registration, login, logout, token verification and profile.
pub struct AuthService {
    pool: DbPool,
    keys: JwtKeys,
    algorithm: PasswordAlgorithm,
    pub cookie_secure: bool,
    pub login_limiter: RateLimiter,
}

impl AuthService {
    pub fn new(pool: DbPool, config: &AppConfig) -> Self {
        Self {
            pool,
            keys: JwtKeys::new(config.jwt_secret.expose(), config.jwt_ttl_seconds),
            algorithm: config.password_algorithm,
            cookie_secure: config.cookie_secure,
            login_limiter: RateLimiter::per_minute(config.login_rate_per_minute),
        }
    }

    pub fn token_ttl_seconds(&self) -> i64 {
        self.keys.ttl_seconds
    }

    async fn hash(&self, password: String) -> Result<String, AppException> {
        let algorithm = self.algorithm;
        tokio::task::spawn_blocking(move || hash_password(&password, algorithm))
            .await
            .map_err(|e| AppException::Internal(e.to_string()))?
    }

    /// Creates a FARMER account plus a default farm the new user owns.
    pub async fn register(
        &self,
        req: ValidRegister,
        request_id: Option<String>,
    ) -> Result<AuthOutcome, AppException> {
        let password_hash = self.hash(req.password.clone()).await?;
        let user_id = db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                let username = match req.username.clone() {
                    Some(u) => u,
                    None => derive_username(req.email.as_deref().unwrap_or("user")),
                };
                if find_by_identifier(conn, &username)?.is_some()
                    || match req.email.as_deref() {
                        Some(e) => find_by_identifier(conn, e)?.is_some(),
                        None => false,
                    }
                {
                    return Err(AppException::Conflict(
                        "an account with this email or username already exists".into(),
                    ));
                }
                let id = insert_user_with_role(
                    conn,
                    NewUser {
                        username: &username,
                        email: req.email.as_deref(),
                        name: &req.name,
                        password: &password_hash,
                        parent_user_id: None,
                        status: Status::Active.code(),
                        created_by: None,
                    },
                    GlobalRole::Farmer,
                    None,
                )?;
                let farm_name = format!("{}'s farm", req.name);
                let farm_name: String = farm_name.chars().take(120).collect();
                let farm_id: i32 = diesel::insert_into(farms::table)
                    .values(NewFarm {
                        name: &farm_name,
                        location: None,
                        area_hectares: None,
                        owner_user_id: id,
                    })
                    .returning(farms::id)
                    .get_result(conn)?;
                diesel::insert_into(farm_memberships::table)
                    .values(NewMembership {
                        farm_id,
                        user_id: id,
                        role: FarmRole::FarmOwner.as_str(),
                        created_by: Some(id),
                    })
                    .execute(conn)?;
                audit_service::record(
                    conn,
                    NewAudit::new(Some(id), "auth.register", "user")
                        .entity(id)
                        .farm(Some(farm_id))
                        .request(request_id),
                )?;
                Ok(id)
            })
        })
        .await?;
        let user = self.me(user_id).await?;
        let token = self
            .keys
            .issue(user.id, user.email.clone(), Some(user.role.clone()), 0)?;
        Ok(AuthOutcome { token, user })
    }

    pub async fn login(
        &self,
        identifier: String,
        password: String,
        request_id: Option<String>,
    ) -> Result<AuthOutcome, AppException> {
        let algorithm = self.algorithm;
        let (user_id, version) = db::run(&self.pool, move |conn| {
            let Some(found) = find_by_identifier(conn, &identifier)? else {
                dummy_verify(&password);
                audit_service::record(
                    conn,
                    NewAudit::new(None, "auth.login_failed", "user")
                        .detail(json!({ "reason": "unknown_identifier" }))
                        .request(request_id),
                )?;
                return Err(AppException::InvalidCredentials);
            };
            let verified = verify_password(&password, &found.password, algorithm);
            if verified == Verified::No || found.status != Status::Active.code() {
                audit_service::record(
                    conn,
                    NewAudit::new(Some(found.id), "auth.login_failed", "user")
                        .entity(found.id)
                        .detail(json!({ "reason": if verified == Verified::No { "bad_password" } else { "inactive" } }))
                        .request(request_id),
                )?;
                return Err(AppException::InvalidCredentials);
            }
            if verified == Verified::YesNeedsRehash {
                let upgraded = hash_password(&password, algorithm)?;
                diesel::update(user::table.find(found.id))
                    .set(user::password.eq(upgraded))
                    .execute(conn)?;
            }
            audit_service::record(
                conn,
                NewAudit::new(Some(found.id), "auth.login", "user")
                    .entity(found.id)
                    .request(request_id),
            )?;
            Ok((found.id, found.token_version))
        })
        .await?;
        let user = self.me(user_id).await?;
        let token = self.keys.issue(
            user.id,
            user.email.clone(),
            Some(user.role.clone()),
            version,
        )?;
        Ok(AuthOutcome { token, user })
    }

    /// Revokes every token issued to the user so far.
    pub async fn logout(
        &self,
        user_id: i32,
        request_id: Option<String>,
    ) -> Result<(), AppException> {
        db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                bump_token_version(conn, user_id)?;
                audit_service::record(
                    conn,
                    NewAudit::new(Some(user_id), "auth.logout", "user")
                        .entity(user_id)
                        .request(request_id),
                )
            })
        })
        .await
    }

    pub async fn change_password(
        &self,
        user_id: i32,
        req: ChangePasswordRequest,
        request_id: Option<String>,
    ) -> Result<AuthOutcome, AppException> {
        validate_password(&req.new_password)?;
        let new_hash = self.hash(req.new_password.clone()).await?;
        let algorithm = self.algorithm;
        let version = db::run(&self.pool, move |conn| {
            conn.transaction(|conn| {
                let found: UserRow = user::table
                    .find(user_id)
                    .select(UserRow::as_select())
                    .first(conn)?;
                if verify_password(&req.current_password, &found.password, algorithm)
                    == Verified::No
                {
                    return Err(AppException::InvalidCredentials);
                }
                diesel::update(user::table.find(user_id))
                    .set((
                        user::password.eq(new_hash),
                        user::updated_at.eq(chrono::Utc::now().timestamp()),
                    ))
                    .execute(conn)?;
                let v = bump_token_version(conn, user_id)?;
                audit_service::record(
                    conn,
                    NewAudit::new(Some(user_id), "auth.password_changed", "user")
                        .entity(user_id)
                        .request(request_id),
                )?;
                Ok(v)
            })
        })
        .await?;
        let user = self.me(user_id).await?;
        let token = self.keys.issue(
            user.id,
            user.email.clone(),
            Some(user.role.clone()),
            version,
        )?;
        Ok(AuthOutcome { token, user })
    }

    /// Verifies a token and re-checks the account (active, token not revoked).
    pub async fn authenticate(&self, token: &str) -> Result<AuthUser, AppException> {
        let claims = self.keys.verify(token)?;
        db::run(&self.pool, move |conn| {
            let found: Option<UserRow> = user::table
                .find(claims.id)
                .select(UserRow::as_select())
                .first(conn)
                .optional()?;
            let found = found.ok_or(AppException::Unauthorized)?;
            if found.status != Status::Active.code() || found.token_version != claims.ver {
                return Err(AppException::Unauthorized);
            }
            Ok(AuthUser {
                id: found.id,
                username: found.username,
                role: global_role(conn, found.id)?,
            })
        })
        .await
    }

    pub async fn me(&self, user_id: i32) -> Result<MeDto, AppException> {
        db::run(&self.pool, move |conn| load_me(conn, user_id)).await
    }

    pub async fn update_profile(
        &self,
        user_id: i32,
        req: UpdateProfileRequest,
    ) -> Result<MeDto, AppException> {
        let name = req
            .name
            .as_deref()
            .map(|n| validate::text("name", n, 1, 100))
            .transpose()?;
        let phone = validate::optional_text("phone", req.phone.as_deref(), 20)?;
        db::run(&self.pool, move |conn| {
            let now = chrono::Utc::now().timestamp();
            if let Some(n) = name {
                diesel::update(user::table.find(user_id))
                    .set((user::name.eq(n), user::updated_at.eq(now)))
                    .execute(conn)?;
            }
            if let Some(p) = phone {
                diesel::update(user::table.find(user_id))
                    .set((user::phone.eq(p), user::updated_at.eq(now)))
                    .execute(conn)?;
            }
            load_me(conn, user_id)
        })
        .await
    }
}

pub fn find_by_identifier(
    conn: &mut PgConnection,
    identifier: &str,
) -> Result<Option<UserRow>, AppException> {
    let lower = identifier.to_ascii_lowercase();
    Ok(user::table
        .filter(
            user::username
                .eq(identifier)
                .or(user::email.eq(identifier))
                .or(user::email.eq(lower)),
        )
        .select(UserRow::as_select())
        .first(conn)
        .optional()?)
}

/// Highest global role among the user's active role grants.
pub fn global_role(conn: &mut PgConnection, user_id: i32) -> Result<GlobalRole, AppException> {
    let names: Vec<String> = user_role::table
        .inner_join(role::table)
        .filter(user_role::user_id.eq(user_id))
        .filter(user_role::status.eq(Status::Active.code()))
        .select(role::name)
        .load(conn)?;
    let roles: Vec<GlobalRole> = names
        .iter()
        .map(|n| GlobalRole::from_value(n).unwrap_or(GlobalRole::Farmer))
        .collect();
    Ok(if roles.contains(&GlobalRole::Admin) {
        GlobalRole::Admin
    } else if roles.contains(&GlobalRole::Farmer) || roles.is_empty() {
        GlobalRole::Farmer
    } else {
        GlobalRole::Worker
    })
}

pub fn insert_user_with_role(
    conn: &mut PgConnection,
    new_user: NewUser<'_>,
    global: GlobalRole,
    created_by: Option<i32>,
) -> Result<i32, AppException> {
    let id: i32 = diesel::insert_into(user::table)
        .values(&new_user)
        .returning(user::id)
        .get_result(conn)?;
    let role_id: Option<i32> = role::table
        .filter(role::name.eq(global.as_str()))
        .select(role::id)
        .first(conn)
        .optional()?;
    if let Some(role_id) = role_id {
        diesel::insert_into(user_role::table)
            .values(NewUserRole {
                user_id: id,
                role_id,
                status: Status::Active.code(),
                created_by,
            })
            .execute(conn)?;
    }
    Ok(id)
}

fn bump_token_version(conn: &mut PgConnection, user_id: i32) -> Result<i32, AppException> {
    Ok(diesel::update(user::table.find(user_id))
        .set(user::token_version.eq(user::token_version + 1))
        .returning(user::token_version)
        .get_result(conn)?)
}

pub fn load_me(conn: &mut PgConnection, user_id: i32) -> Result<MeDto, AppException> {
    let found: UserRow = user::table
        .find(user_id)
        .select(UserRow::as_select())
        .first(conn)?;
    let farms: Vec<(i32, String, String)> = farm_memberships::table
        .inner_join(farms::table)
        .filter(farm_memberships::user_id.eq(user_id))
        .filter(farm_memberships::status.eq(Status::Active.code()))
        .filter(farms::status.eq(Status::Active.code()))
        .order(farms::id.asc())
        .select((farms::id, farms::name, farm_memberships::role))
        .load(conn)?;
    Ok(MeDto {
        id: found.id,
        username: found.username,
        name: found.name,
        email: found.email,
        phone: found.phone,
        role: global_role(conn, user_id)?.as_str().to_string(),
        farms: farms
            .into_iter()
            .filter_map(|(farm_id, farm_name, r)| {
                FarmRole::from_value(&r).map(|role| FarmMembershipSummary {
                    farm_id,
                    farm_name,
                    role,
                })
            })
            .collect(),
    })
}

/// `asha@example.com` → `asha1234` (legacy behaviour: local part + random digits).
fn derive_username(email: &str) -> String {
    use rand::Rng;
    let base: String = email
        .split('@')
        .next()
        .unwrap_or("user")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
        .take(24)
        .collect();
    let base = if base.len() < 3 {
        "user".to_string()
    } else {
        base
    };
    format!("{base}{}", rand::thread_rng().gen_range(1000..10000))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derived_usernames_are_valid() {
        for e in ["asha@example.com", "a@b.co", "weird+chars!@x.io"] {
            let u = derive_username(e);
            assert!(validate::username(&u).is_ok(), "{u}");
        }
    }
}
