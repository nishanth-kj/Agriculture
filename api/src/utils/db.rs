use std::time::Duration;

use diesel::pg::PgConnection;
use diesel::r2d2::{self, ConnectionManager};

pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;
pub type DbConn = r2d2::PooledConnection<ConnectionManager<PgConnection>>;

/// Creates the connection pool without opening a connection up front, so the HTTP
/// server can start (and report "not ready") while PostgreSQL is still coming up.
pub fn create_pool(database_url: &str, max_size: u32) -> DbPool {
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    r2d2::Pool::builder()
        .max_size(max_size)
        .connection_timeout(Duration::from_secs(5))
        .build_unchecked(manager)
}

/// Runs blocking Diesel work on the blocking thread pool and maps pool/join errors to
/// [`AppException`]. Works under both the Actix runtime (API) and plain Tokio (worker).
pub async fn run<F, T>(pool: &DbPool, f: F) -> Result<T, crate::exceptions::AppException>
where
    F: FnOnce(&mut PgConnection) -> Result<T, crate::exceptions::AppException> + Send + 'static,
    T: Send + 'static,
{
    let pool = pool.clone();
    tokio::task::spawn_blocking(move || {
        let mut conn = pool.get()?;
        f(&mut conn)
    })
    .await
    .map_err(|e| crate::exceptions::AppException::Internal(format!("blocking task: {e}")))?
}
