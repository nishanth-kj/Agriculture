use actix_web::http::StatusCode;
use actix_web::{HttpResponse, ResponseError};
use serde_json::{json, Value};
use thiserror::Error;

use crate::constants::ErrorStatus;
use crate::models::response::{ApiErrorDetail, ApiResponse};

/// Error type returned by every handler and service.
///
/// Rendered as the failure envelope
/// `{ "status": 0, "data": null, "error": { "errorCode", "errorMessage", "field" } }`:
/// `errorCode` comes from [`ErrorStatus`], `errorMessage` is a fixed message for that code,
/// and `field` carries the actual error. Internal details are logged, never sent.
#[derive(Debug, Error)]
pub enum AppException {
    #[error("{0}")]
    BadRequest(String),
    #[error("authentication is required")]
    Unauthorized,
    #[error("invalid username/email or password")]
    InvalidCredentials,
    #[error("you do not have access to this resource")]
    Forbidden,
    #[error("{0} not found")]
    NotFound(&'static str),
    #[error("{0}")]
    Conflict(String),
    #[error("too many requests, try again later")]
    TooManyRequests,
    #[error("service unavailable: {0}")]
    Unavailable(String),
    #[error("internal error")]
    Internal(String),
}

impl AppException {
    pub fn error_status(&self) -> ErrorStatus {
        match self {
            AppException::BadRequest(_) => ErrorStatus::VALIDATION_ERROR,
            AppException::Unauthorized => ErrorStatus::UNAUTHORIZED,
            AppException::InvalidCredentials => ErrorStatus::INVALID_CREDENTIALS,
            AppException::Forbidden => ErrorStatus::FORBIDDEN,
            AppException::NotFound(_) => ErrorStatus::NOT_FOUND,
            AppException::Conflict(_) => ErrorStatus::CONFLICT,
            AppException::TooManyRequests => ErrorStatus::TOO_MANY_REQUESTS,
            AppException::Unavailable(_) => ErrorStatus::SERVICE_UNAVAILABLE,
            AppException::Internal(_) => ErrorStatus::INTERNAL_ERROR,
        }
    }

    /// Fixed, user-facing message for each error code.
    pub fn error_message(&self) -> &'static str {
        match self.error_status() {
            ErrorStatus::VALIDATION_ERROR => "The request is not valid",
            ErrorStatus::UNAUTHORIZED => "Authentication is required",
            ErrorStatus::INVALID_CREDENTIALS => "Invalid username/email or password",
            ErrorStatus::FORBIDDEN => "You do not have permission to perform this action",
            ErrorStatus::NOT_FOUND => "The requested resource was not found",
            ErrorStatus::CONFLICT => "The request conflicts with existing data",
            ErrorStatus::TOO_MANY_REQUESTS => "Too many requests, try again later",
            ErrorStatus::SERVICE_UNAVAILABLE => "The service is temporarily unavailable",
            ErrorStatus::INTERNAL_ERROR => "An internal server error occurred",
        }
    }

    /// The actual error, safe to send to the client.
    pub fn field(&self) -> Option<Value> {
        match self {
            AppException::BadRequest(detail) | AppException::Conflict(detail) => {
                Some(json!({ "detail": detail }))
            }
            AppException::NotFound(resource) => Some(json!({ "resource": resource })),
            AppException::Unavailable(detail) => Some(json!({
                "detail": crate::utils::telemetry::redact_sensitive(detail)
            })),
            AppException::Unauthorized
            | AppException::InvalidCredentials
            | AppException::Forbidden
            | AppException::TooManyRequests
            | AppException::Internal(_) => None,
        }
    }

    pub fn detail(&self) -> ApiErrorDetail {
        ApiErrorDetail {
            error_code: self.error_status().value().to_string(),
            error_message: self.error_message().to_string(),
            field: self.field(),
        }
    }
}

impl ResponseError for AppException {
    fn status_code(&self) -> StatusCode {
        match self {
            AppException::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppException::Unauthorized | AppException::InvalidCredentials => {
                StatusCode::UNAUTHORIZED
            }
            AppException::Forbidden => StatusCode::FORBIDDEN,
            AppException::NotFound(_) => StatusCode::NOT_FOUND,
            AppException::Conflict(_) => StatusCode::CONFLICT,
            AppException::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,
            AppException::Unavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            AppException::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        if let AppException::Internal(detail) = self {
            let safe_detail = crate::utils::telemetry::redact_sensitive(detail);
            tracing::error!(detail = %safe_detail, "internal error");
        }
        ApiResponse::failure(self.status_code(), self.detail())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_errors_do_not_leak_details() {
        let e = AppException::Internal("password=hunter2".into());
        let d = e.detail();
        assert_eq!(e.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(d.error_code, "INTERNAL_ERROR");
        assert!(d.field.is_none());
        assert!(!serde_json::to_string(&d).unwrap().contains("hunter2"));
    }

    #[test]
    fn not_found_maps_to_404() {
        let e = AppException::NotFound("farm");
        let d = e.detail();
        assert_eq!(e.status_code(), StatusCode::NOT_FOUND);
        assert_eq!(d.error_code, "NOT_FOUND");
        assert_eq!(d.field, Some(json!({ "resource": "farm" })));
    }

    #[test]
    fn validation_errors_carry_the_actual_message() {
        let d = AppException::BadRequest("`name` is required".into()).detail();
        assert_eq!(d.error_code, "VALIDATION_ERROR");
        assert_eq!(d.error_message, "The request is not valid");
        assert_eq!(d.field, Some(json!({ "detail": "`name` is required" })));
        let body = serde_json::to_value(&d).unwrap();
        assert!(body.get("errorCode").is_some() && body.get("errorMessage").is_some());
    }
}
