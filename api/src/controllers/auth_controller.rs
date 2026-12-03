use actix_web::cookie::{time::Duration as CookieDuration, Cookie, SameSite};
use actix_web::http::header;
use actix_web::{web, HttpRequest, HttpResponse};
use tracing_actix_web::RequestId;

use crate::constants::AUTH_COOKIE_NAME;
use crate::guards::AuthUser;
use crate::models::dtos::{
    AuthResponse, ChangePasswordRequest, LoginRequest, MeDto, NotificationDto, Page, PageQuery,
    RegisterRequest, UpdateProfileRequest,
};
use crate::services::auth_service::AuthOutcome;
use crate::services::{metrics, AuthService, NotificationService};
use crate::utils::AppError;

pub fn rid(id: &RequestId) -> Option<String> {
    Some(id.to_string())
}

fn auth_cookie(token: &str, secure: bool, max_age_seconds: i64) -> Cookie<'static> {
    Cookie::build(AUTH_COOKIE_NAME, token.to_string())
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Strict)
        .path("/")
        .max_age(CookieDuration::seconds(max_age_seconds))
        .finish()
}

fn auth_response(
    auth: &AuthService,
    outcome: AuthOutcome,
    status: actix_web::http::StatusCode,
) -> HttpResponse {
    let ttl = auth.token_ttl_seconds();
    HttpResponse::build(status)
        .insert_header((header::CACHE_CONTROL, "no-store"))
        .cookie(auth_cookie(&outcome.token, auth.cookie_secure, ttl))
        .json(AuthResponse {
            token: outcome.token,
            token_type: "Bearer",
            expires_in: ttl,
            user: outcome.user,
        })
}

fn rate_limit(auth: &AuthService, req: &HttpRequest, identifier: &str) -> Result<(), AppError> {
    let ip = req
        .connection_info()
        .realip_remote_addr()
        .map(str::to_string)
        .or_else(|| req.peer_addr().map(|a| a.ip().to_string()))
        .unwrap_or_else(|| "unknown".into());
    let ok_ip = auth.login_limiter.check(&format!("ip:{ip}"));
    let ok_id = auth
        .login_limiter
        .check(&format!("id:{}", identifier.to_ascii_lowercase()));
    if ok_ip && ok_id {
        Ok(())
    } else {
        metrics::inc(&metrics::LOGIN_RATE_LIMITED);
        Err(AppError::TooManyRequests)
    }
}

#[utoipa::path(
    post, path = "/api/v1/auth/register", tag = "Auth",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "Account and default farm created; sets the `token` cookie", body = AuthResponse),
        (status = 400, description = "Validation error", body = crate::utils::ProblemDetails),
        (status = 409, description = "Email or username taken", body = crate::utils::ProblemDetails),
        (status = 429, description = "Too many attempts", body = crate::utils::ProblemDetails)
    )
)]
pub async fn register(
    req: HttpRequest,
    auth: web::Data<AuthService>,
    body: web::Json<RegisterRequest>,
    request_id: RequestId,
) -> Result<HttpResponse, AppError> {
    let body = body.into_inner().validate()?;
    let key = body
        .email
        .clone()
        .or(body.username.clone())
        .unwrap_or_default();
    rate_limit(&auth, &req, &key)?;
    let outcome = auth.register(body, rid(&request_id)).await?;
    Ok(auth_response(
        &auth,
        outcome,
        actix_web::http::StatusCode::CREATED,
    ))
}

#[utoipa::path(
    post, path = "/api/v1/auth/login", tag = "Auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Logged in; sets the `token` cookie", body = AuthResponse),
        (status = 401, description = "Invalid credentials", body = crate::utils::ProblemDetails),
        (status = 429, description = "Too many attempts", body = crate::utils::ProblemDetails)
    )
)]
pub async fn login(
    req: HttpRequest,
    auth: web::Data<AuthService>,
    body: web::Json<LoginRequest>,
    request_id: RequestId,
) -> Result<HttpResponse, AppError> {
    let identifier = body.identifier()?;
    rate_limit(&auth, &req, &identifier)?;
    let outcome = auth
        .login(identifier, body.into_inner().password, rid(&request_id))
        .await?;
    Ok(auth_response(
        &auth,
        outcome,
        actix_web::http::StatusCode::OK,
    ))
}

#[utoipa::path(
    post, path = "/api/v1/auth/logout", tag = "Auth",
    responses((status = 204, description = "All tokens of this user revoked; cookie cleared")),
    security(("bearer" = []))
)]
pub async fn logout(
    user: AuthUser,
    auth: web::Data<AuthService>,
    request_id: RequestId,
) -> Result<HttpResponse, AppError> {
    auth.logout(user.id, rid(&request_id)).await?;
    Ok(HttpResponse::NoContent()
        .insert_header((header::CACHE_CONTROL, "no-store"))
        .cookie(auth_cookie("", auth.cookie_secure, 0))
        .finish())
}

#[utoipa::path(
    get, path = "/api/v1/me", tag = "Me",
    responses(
        (status = 200, description = "Current user with farm memberships", body = MeDto),
        (status = 401, description = "Not authenticated", body = crate::utils::ProblemDetails)
    ),
    security(("bearer" = []))
)]
pub async fn me(user: AuthUser, auth: web::Data<AuthService>) -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(auth.me(user.id).await?))
}

#[utoipa::path(
    patch, path = "/api/v1/me", tag = "Me",
    request_body = UpdateProfileRequest,
    responses((status = 200, description = "Updated profile", body = MeDto)),
    security(("bearer" = []))
)]
pub async fn update_me(
    user: AuthUser,
    auth: web::Data<AuthService>,
    body: web::Json<UpdateProfileRequest>,
) -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(auth.update_profile(user.id, body.into_inner()).await?))
}

#[utoipa::path(
    post, path = "/api/v1/me/password", tag = "Me",
    request_body = ChangePasswordRequest,
    responses(
        (status = 200, description = "Password changed; other sessions are signed out", body = AuthResponse),
        (status = 401, description = "Current password wrong", body = crate::utils::ProblemDetails)
    ),
    security(("bearer" = []))
)]
pub async fn change_password(
    req: HttpRequest,
    user: AuthUser,
    auth: web::Data<AuthService>,
    body: web::Json<ChangePasswordRequest>,
    request_id: RequestId,
) -> Result<HttpResponse, AppError> {
    rate_limit(&auth, &req, &format!("pw:{}", user.id))?;
    let outcome = auth
        .change_password(user.id, body.into_inner(), rid(&request_id))
        .await?;
    Ok(auth_response(
        &auth,
        outcome,
        actix_web::http::StatusCode::OK,
    ))
}

#[utoipa::path(
    get, path = "/api/v1/me/notifications", tag = "Me",
    params(PageQuery),
    responses((status = 200, description = "Notifications, newest first", body = Page<NotificationDto>)),
    security(("bearer" = []))
)]
pub async fn notifications(
    user: AuthUser,
    svc: web::Data<NotificationService>,
    q: web::Query<PageQuery>,
) -> Result<HttpResponse, AppError> {
    let page = q.into_inner().validate()?;
    Ok(HttpResponse::Ok().json(svc.list(user, page).await?))
}

#[utoipa::path(
    post, path = "/api/v1/me/notifications/{id}/read", tag = "Me",
    params(("id" = i64, Path, description = "Notification id")),
    responses(
        (status = 200, description = "Marked read", body = NotificationDto),
        (status = 404, description = "Not found", body = crate::utils::ProblemDetails)
    ),
    security(("bearer" = []))
)]
pub async fn read_notification(
    user: AuthUser,
    svc: web::Data<NotificationService>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(svc.mark_read(user, path.into_inner()).await?))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/auth")
            .route("/register", web::post().to(register))
            .route("/login", web::post().to(login))
            .route("/logout", web::post().to(logout)),
    )
    .service(
        web::scope("/me")
            .route("", web::get().to(me))
            .route("", web::patch().to(update_me))
            .route("/password", web::post().to(change_password))
            .route("/notifications", web::get().to(notifications))
            .route(
                "/notifications/{id}/read",
                web::post().to(read_notification),
            ),
    );
}
