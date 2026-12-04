use crate::define_code_value_enum;

define_code_value_enum! {
    /// Error status code (HTTP status) and errorCode value pairs
    pub enum ErrorStatus(i32, &'static str) {
        ValidationError(400, "VALIDATION_ERROR"),
        Unauthorized(401, "UNAUTHORIZED"),
        InvalidCredentials(4011, "INVALID_CREDENTIALS"),
        Forbidden(403, "FORBIDDEN"),
        NotFound(404, "NOT_FOUND"),
        Conflict(409, "CONFLICT"),
        TooManyRequests(429, "TOO_MANY_REQUESTS"),
        InternalError(500, "INTERNAL_ERROR"),
        ServiceUnavailable(503, "SERVICE_UNAVAILABLE"),
    }
}
