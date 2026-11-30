use std::time::Duration;

use diesel::pg::PgConnection;
use diesel::r2d2::{self, ConnectionManager};
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};

pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;
pub type DbConn = r2d2::PooledConnection<ConnectionManager<PgConnection>>;

/// Migrations compiled into the binary from `api/migrations/`.
pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

/// Creates the connection pool without opening a connection up front, so the HTTP
/// server can start (and report "not ready") while PostgreSQL is still coming up.
pub fn create_pool(database_url: &str, max_size: u32) -> DbPool {
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    r2d2::Pool::builder()
        .max_size(max_size)
        .connection_timeout(Duration::from_secs(5))
        .build_unchecked(manager)
}

/// Applies any pending embedded migrations and returns how many ran.
pub fn run_migrations(pool: &DbPool) -> Result<usize, Box<dyn std::error::Error + Send + Sync>> {
    let mut conn = pool.get()?;
    let applied = conn.run_pending_migrations(MIGRATIONS)?;
    Ok(applied.len())
}

/// Runs blocking Diesel work on the blocking thread pool and maps pool/join errors to
/// [`AppError`]. Works under both the Actix runtime (API) and plain Tokio (worker).
pub async fn run<F, T>(pool: &DbPool, f: F) -> Result<T, crate::utils::AppError>
where
    F: FnOnce(&mut PgConnection) -> Result<T, crate::utils::AppError> + Send + 'static,
    T: Send + 'static,
{
    let pool = pool.clone();
    tokio::task::spawn_blocking(move || {
        let mut conn = pool.get()?;
        f(&mut conn)
    })
    .await
    .map_err(|e| crate::utils::AppError::Internal(format!("blocking task: {e}")))?
}
