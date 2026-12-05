use actix_cors::Cors;
use actix_web::http;
use actix_web::middleware::DefaultHeaders;

use crate::utils::telemetry::REQUEST_ID_HEADER;
use crate::utils::trace_context::TRACEPARENT_HEADER;

/// Restrictive, environment-specific CORS policy shared by the server and integration tests.
pub fn build_cors(origins: &[String]) -> Cors {
    origins
        .iter()
        .fold(Cors::default(), |cors, origin| cors.allowed_origin(origin))
        .allowed_methods(vec!["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"])
        .allowed_headers(vec![
            http::header::AUTHORIZATION,
            http::header::ACCEPT,
            http::header::CONTENT_TYPE,
            http::header::HeaderName::from_static("idempotency-key"),
            http::header::HeaderName::from_static("x-farm-id"),
        ])
        .expose_headers(vec![
            http::header::HeaderName::from_static(REQUEST_ID_HEADER),
            http::header::HeaderName::from_static(TRACEPARENT_HEADER),
        ])
        .supports_credentials()
        .max_age(3600)
}

/// Security response headers applied to every API response.
pub fn security_headers() -> DefaultHeaders {
    DefaultHeaders::new()
        .add(("X-Content-Type-Options", "nosniff"))
        .add(("X-Frame-Options", "DENY"))
        .add(("Referrer-Policy", "no-referrer"))
        .add((
            "Permissions-Policy",
            "camera=(), microphone=(), geolocation=()",
        ))
}
