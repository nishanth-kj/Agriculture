use crate::define_code_value_enum;

define_code_value_enum! {
    /// Error status code (HTTP status) and errorCode value pairs
    pub enum ErrorStatus(i32, &'static str) {
        VALIDATION_ERROR(400, "VALIDATION_ERROR"),
        UNAUTHORIZED(401, "UNAUTHORIZED"),
        INVALID_CREDENTIALS(4011, "INVALID_CREDENTIALS"),
        FORBIDDEN(403, "FORBIDDEN"),
        NOT_FOUND(404, "NOT_FOUND"),
        CONFLICT(409, "CONFLICT"),
        TOO_MANY_REQUESTS(429, "TOO_MANY_REQUESTS"),
        INTERNAL_ERROR(500, "INTERNAL_ERROR"),
        SERVICE_UNAVAILABLE(503, "SERVICE_UNAVAILABLE"),
    }
}
