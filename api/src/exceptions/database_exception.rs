use crate::exceptions::AppException;

impl From<diesel::result::Error> for AppException {
    fn from(e: diesel::result::Error) -> Self {
        match e {
            diesel::result::Error::NotFound => AppException::NotFound("resource"),
            diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::UniqueViolation,
                info,
            ) => AppException::Conflict(format!(
                "already exists ({})",
                info.constraint_name().unwrap_or("unique")
            )),
            other => AppException::Internal(other.to_string()),
        }
    }
}

impl From<r2d2::Error> for AppException {
    fn from(e: r2d2::Error) -> Self {
        AppException::Unavailable(format!("database pool: {e}"))
    }
}

impl From<actix_web::error::BlockingError> for AppException {
    fn from(e: actix_web::error::BlockingError) -> Self {
        AppException::Internal(e.to_string())
    }
}
