use diesel::sql_query;
use diesel::RunQueryDsl;

use crate::exceptions::AppException;
use crate::utils::db::DbPool;

#[derive(Clone)]
pub struct HealthService {
    pool: DbPool,
}

impl HealthService {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    /// Runs `SELECT 1` on a pooled connection. Blocking — call through `web::block`.
    pub fn ping_database(&self) -> Result<(), AppException> {
        let mut conn = self.pool.get()?;
        sql_query("SELECT 1").execute(&mut conn)?;
        Ok(())
    }
}
