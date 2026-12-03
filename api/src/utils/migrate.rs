//! SQL migrations (same pattern as SKY).
//!
//! One plain SQL file per version in `api/migrations/`, named `V0001_<name>.sql`.
//! `build.rs` embeds every file at compile time; they run in file-name order, each in its
//! own transaction, and applied versions are recorded in `schema_migrations`.

use std::collections::HashSet;

use diesel::connection::SimpleConnection;
use diesel::pg::PgConnection;
use diesel::prelude::*;
use diesel::sql_types::{Nullable, Text};

use crate::db::DbPool;

include!(concat!(env!("OUT_DIR"), "/migrations.rs"));

/// Versions written by the old `diesel_migrations` runner, mapped to the new file names.
/// Used once to carry over databases migrated before the switch.
const DIESEL_VERSIONS: &[(&str, &str)] = &[
    ("20261130000001", "V0001_legacy_baseline"),
    ("20261130000002", "V0002_farms_auth_audit"),
    ("20261130000003", "V0003_jobs"),
    ("20261130000004", "V0004_schedules_notifications"),
];

#[derive(QueryableByName)]
struct Version {
    #[diesel(sql_type = Text)]
    version: String,
}

#[derive(QueryableByName)]
struct RegClass {
    #[diesel(sql_type = Nullable<Text>)]
    name: Option<String>,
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

    import_diesel_history(conn).map_err(|e| format!("import diesel migration history: {e}"))?;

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

/// Copies rows from diesel's `__diesel_schema_migrations` (if present) so a database
/// migrated by the old runner does not re-run those files.
fn import_diesel_history(conn: &mut PgConnection) -> QueryResult<()> {
    let exists =
        diesel::sql_query("SELECT to_regclass('__diesel_schema_migrations')::text AS name")
            .get_result::<RegClass>(conn)?
            .name
            .is_some();
    if !exists {
        return Ok(());
    }
    let old: HashSet<String> =
        diesel::sql_query("SELECT version::text AS version FROM __diesel_schema_migrations")
            .load::<Version>(conn)?
            .into_iter()
            .map(|row| row.version)
            .collect();
    for (diesel_version, version) in DIESEL_VERSIONS {
        if old.contains(*diesel_version) {
            diesel::sql_query(
                "INSERT INTO schema_migrations (version) VALUES ($1) ON CONFLICT DO NOTHING",
            )
            .bind::<Text, _>(*version)
            .execute(conn)?;
        }
    }
    Ok(())
}
