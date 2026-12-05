use actix_web::http::StatusCode;
use actix_web::HttpResponse;
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;

/// Envelope of every API response.
///
/// * success: `{ "status": 1, "data": <payload>, "error": null }`
/// * failure: `{ "status": 0, "data": null, "error": { "errorCode", "errorMessage", "field" } }`
#[derive(Debug, Serialize, ToSchema)]
pub struct ApiResponse<T> {
    /// `1` on success, `0` on failure.
    pub status: i32,
    pub data: Option<T>,
    pub error: Option<ApiErrorDetail>,
}

/// Error part of the envelope.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApiErrorDetail {
    /// Stable code from `ErrorStatus`, e.g. `VALIDATION_ERROR`, `NOT_FOUND`.
    pub error_code: String,
    /// Fixed, user-facing message for the code.
    pub error_message: String,
    /// The actual error, e.g. `{ "detail": "`name` must be between 1 and 120 characters" }`;
    /// `null` when there is nothing safe to show.
    #[schema(value_type = Option<Object>)]
    pub field: Option<Value>,
}

/// Failure envelope as documented in OpenAPI (`data` is always `null`).
#[derive(Debug, Serialize, ToSchema)]
pub struct ApiErrorResponse {
    /// Always `0`.
    pub status: i32,
    pub data: Option<Value>,
    pub error: ApiErrorDetail,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success_raw(data: T) -> Self {
        Self {
            status: 1,
            data: Some(data),
            error: None,
        }
    }

    /// `200 OK` with `data`.
    pub fn success(data: T) -> HttpResponse {
        Self::with_status(StatusCode::OK, data)
    }

    /// `201 Created` with `data`.
    pub fn created(data: T) -> HttpResponse {
        Self::with_status(StatusCode::CREATED, data)
    }

    /// `202 Accepted` with `data`.
    pub fn accepted(data: T) -> HttpResponse {
        Self::with_status(StatusCode::ACCEPTED, data)
    }

    pub fn with_status(status: StatusCode, data: T) -> HttpResponse {
        HttpResponse::build(status).json(Self::success_raw(data))
    }
}

impl ApiResponse<()> {
    /// `200 OK` with `data: null` (for actions that return nothing, e.g. delete).
    pub fn empty() -> HttpResponse {
        HttpResponse::Ok().json(ApiResponse::<()> {
            status: 1,
            data: None,
            error: None,
        })
    }

    /// Failure envelope with the given HTTP status.
    pub fn failure(status: StatusCode, error: ApiErrorDetail) -> HttpResponse {
        HttpResponse::build(status).json(ApiResponse::<()> {
            status: 0,
            data: None,
            error: Some(error),
        })
    }
}
