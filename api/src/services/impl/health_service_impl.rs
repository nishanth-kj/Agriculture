use crate::services::health_service::HealthServiceTrait;
use diesel::sql_query;
use diesel::RunQueryDsl;

use crate::exceptions::AppException;
use crate::utils::db::DbPool;

#[derive(Clone)]
pub struct HealthServiceImpl {
    pool: DbPool,
}

impl HealthServiceImpl {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

impl HealthServiceTrait for HealthServiceImpl {
    /// Runs `SELECT 1` on a pooled connection. Blocking — call through `web::block`.
    fn ping_database(&self) -> Result<(), AppException> {
        let mut conn = self.pool.get()?;
        sql_query("SELECT 1").execute(&mut conn)?;
        Ok(())
    }
}
