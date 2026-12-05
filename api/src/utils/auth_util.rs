//! Helpers shared by the controllers: request id, the auth cookie and response, and login
//! rate limiting.

use actix_web::cookie_0_18::{time::Duration as CookieDuration, Cookie, SameSite};
use actix_web::http::{header, StatusCode};
use actix_web::{HttpRequest, HttpResponse};
use tracing_actix_web::RequestId;

use crate::config::AUTH_COOKIE_NAME;
use crate::exceptions::AppException;
use crate::models::{ApiResponse, AuthOutcome, AuthResponse};
use crate::services::{AuthServiceImpl, AuthServiceTrait};
use crate::utils::metrics;

/// The request id as a string, for audit and job records.
pub fn rid(id: &RequestId) -> Option<String> {
    Some(id.to_string())
}

/// The HttpOnly, SameSite=Strict session cookie carrying the token.
pub fn auth_cookie(token: &str, secure: bool, max_age_seconds: i64) -> Cookie<'static> {
    Cookie::build((AUTH_COOKIE_NAME, token.to_string()))
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Strict)
        .path("/")
        .max_age(CookieDuration::seconds(max_age_seconds))
        .build()
}

/// Successful login/register: sets the session cookie and returns the token and user.
pub fn auth_response(
    auth: &AuthServiceImpl,
    outcome: AuthOutcome,
    status: StatusCode,
) -> HttpResponse {
    let ttl = auth.token_ttl_seconds();
    HttpResponse::build(status)
        .insert_header((header::CACHE_CONTROL, "no-store"))
        .cookie_0_18(auth_cookie(&outcome.token, auth.cookie_secure, ttl))
        .json(ApiResponse::success_raw(AuthResponse {
            token: outcome.token,
            token_type: "Bearer",
            expires_in: ttl,
            user: outcome.user,
        }))
}

/// Login attempts are limited per client IP and per identifier.
pub fn rate_limit(
    auth: &AuthServiceImpl,
    req: &HttpRequest,
    identifier: &str,
) -> Result<(), AppException> {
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
        Err(AppException::TooManyRequests)
    }
}
