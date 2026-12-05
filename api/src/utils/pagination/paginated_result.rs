use serde::Serialize;
use utoipa::ToSchema;

/// Standard list envelope for every paginated endpoint.
#[derive(Debug, Serialize, ToSchema)]
pub struct Page<T: ToSchema> {
    pub items: Vec<T>,
    /// Total matching items before pagination.
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}
