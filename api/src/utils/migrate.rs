//! SQL migrations.
//!
//! One plain SQL file per version in `api/migrations/`, named `V0001_<name>.sql`.
//! `build.rs` embeds every file at compile time; they run in file-name order, each in its
//! own transaction, and applied versions are recorded in `schema_migrations`.

use std::collections::HashSet;

use diesel::connection::SimpleConnection;
use diesel::pg::PgConnection;
use diesel::prelude::*;
use diesel::sql_types::Text;

use crate::utils::db::DbPool;

include!(concat!(env!("OUT_DIR"), "/migrations.rs"));

#[derive(QueryableByName)]
struct Version {
    #[diesel(sql_type = Text)]
    version: String,
}

/// Applies every pending migration and returns how many ran.
pub fn run_migrations(pool: &DbPool) -> Result<usize, Box<dyn std::error::Error + Send + Sync>> {
    let mut conn = pool.get()?;
    apply_pending(&mut conn).map_err(Into::into)
}

fn apply_pending(conn: &mut PgConnection) -> Result<usize, String> {
    conn.batch_execute(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version TEXT PRIMARY KEY,
            applied_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )",
    )
    .map_err(|e| format!("create schema_migrations: {e}"))?;

    let done: HashSet<String> = diesel::sql_query("SELECT version FROM schema_migrations")
        .load::<Version>(conn)
        .map_err(|e| format!("read schema_migrations: {e}"))?
        .into_iter()
        .map(|row| row.version)
        .collect();

    let mut applied = 0;
    for (version, sql) in MIGRATIONS {
        if done.contains(*version) {
            continue;
        }
        conn.transaction::<_, diesel::result::Error, _>(|conn| {
            conn.batch_execute(sql)?;
            diesel::sql_query("INSERT INTO schema_migrations (version) VALUES ($1)")
                .bind::<Text, _>(*version)
                .execute(conn)?;
            Ok(())
        })
        .map_err(|e| format!("migration {version} failed: {e}"))?;
        tracing::info!(version, "applied migration");
        applied += 1;
    }
    Ok(applied)
}
