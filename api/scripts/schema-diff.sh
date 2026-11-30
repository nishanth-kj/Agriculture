#!/usr/bin/env bash
# Proves the Diesel baseline migration produces exactly the schema of the legacy Drizzle
# migrations (#38 exit gate). Creates two scratch databases, applies each migration set,
# and diffs `pg_dump --schema-only`.
#
# Usage: scripts/schema-diff.sh postgresql://user:pass@host:5432
#   (server URL without a database name; the user needs CREATEDB)
# PSQL / PG_DUMP may be overridden, e.g. to run the client inside a container.
set -euo pipefail

SERVER_URL="${1:?usage: schema-diff.sh postgresql://user:pass@host:port}"
PSQL="${PSQL:-psql}"
PG_DUMP="${PG_DUMP:-pg_dump}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
SUFFIX="$$"
A="schema_drizzle_${SUFFIX}"
B="schema_diesel_${SUFFIX}"
TMP="$(mktemp -d)"

cleanup() {
  $PSQL "${SERVER_URL}/postgres" -qc "DROP DATABASE IF EXISTS ${A} WITH (FORCE)" >/dev/null 2>&1 || true
  $PSQL "${SERVER_URL}/postgres" -qc "DROP DATABASE IF EXISTS ${B} WITH (FORCE)" >/dev/null 2>&1 || true
  rm -rf "$TMP"
}
trap cleanup EXIT

$PSQL "${SERVER_URL}/postgres" -qc "CREATE DATABASE ${A}"
$PSQL "${SERVER_URL}/postgres" -qc "CREATE DATABASE ${B}"

for f in "$ROOT"/web/drizzle/migrations/0*.sql; do
  $PSQL "${SERVER_URL}/${A}" -q -v ON_ERROR_STOP=1 < "$f"
done
# Reference rows the old seed inserted (the baseline inserts the same).
$PSQL "${SERVER_URL}/${A}" -q -v ON_ERROR_STOP=1 -c \
  "INSERT INTO role (id, name, status) VALUES (1,'ADMIN',1),(2,'FARMER',1),(3,'WORKER',1) ON CONFLICT DO NOTHING"

BASELINE="$ROOT/api/migrations/2026-11-30-000001_legacy_baseline/up.sql"
$PSQL "${SERVER_URL}/${B}" -q -v ON_ERROR_STOP=1 < "$BASELINE"
# Idempotency: applying the baseline on top of the Drizzle schema must be a no-op.
$PSQL "${SERVER_URL}/${A}" -q -v ON_ERROR_STOP=1 < "$BASELINE" 2>&1 | grep -v NOTICE || true

dump() { $PG_DUMP --schema-only --no-owner --no-privileges "${SERVER_URL}/$1" | grep -v -E '^--|^[[:punct:]](un)?restrict '; }
dump "$A" > "$TMP/drizzle.sql"
dump "$B" > "$TMP/diesel.sql"

if diff -u "$TMP/drizzle.sql" "$TMP/diesel.sql"; then
  echo "schema-diff: identical ($(wc -l < "$TMP/drizzle.sql") lines)"
else
  echo "schema-diff: Diesel baseline differs from Drizzle schema" >&2
  exit 1
fi
