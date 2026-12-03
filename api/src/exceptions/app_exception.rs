use actix_web::http::{header::ContentType, StatusCode};
use actix_web::{HttpResponse, ResponseError};
use serde::Serialize;
use thiserror::Error;
use utoipa::ToSchema;

/// Error type returned by every handler and service.
///
/// Rendered as RFC 9457 `application/problem+json` so web and Android clients get
/// one consistent, machine-readable shape. Internal details are logged, never sent.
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

#[derive(Debug, Serialize, ToSchema)]
pub struct ProblemDetails {
    /// URI identifying the problem type.
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub status: u16,
    pub detail: String,
}

impl AppException {
    fn slug(&self) -> &'static str {
        match self {
            AppException::BadRequest(_) => "bad-request",
            AppException::Unauthorized => "unauthorized",
            AppException::InvalidCredentials => "invalid-credentials",
            AppException::Forbidden => "forbidden",
            AppException::NotFound(_) => "not-found",
            AppException::Conflict(_) => "conflict",
            AppException::TooManyRequests => "too-many-requests",
            AppException::Unavailable(_) => "unavailable",
            AppException::Internal(_) => "internal",
        }
    }

    pub fn problem(&self) -> ProblemDetails {
        let status = self.status_code();
        ProblemDetails {
            kind: format!("https://agriculture.dev/problems/{}", self.slug()),
            title: status.canonical_reason().unwrap_or("Error").to_string(),
            status: status.as_u16(),
            detail: self.to_string(),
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
        HttpResponse::build(self.status_code())
            .insert_header(ContentType(mime_problem_json()))
            .json(self.problem())
    }
}

fn mime_problem_json() -> actix_web::mime::Mime {
    "application/problem+json".parse().expect("valid mime")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_errors_do_not_leak_details() {
        let p = AppException::Internal("password=hunter2".into()).problem();
        assert_eq!(p.status, 500);
        assert!(!p.detail.contains("hunter2"));
    }

    #[test]
    fn not_found_maps_to_404() {
        let p = AppException::NotFound("farm").problem();
        assert_eq!(p.status, 404);
        assert_eq!(p.detail, "farm not found");
        assert!(p.kind.ends_with("/not-found"));
    }
}
