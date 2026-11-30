#!/usr/bin/env bash
# Restores a dump made by pg-backup.sh into a database and verifies it (#46).
#
#   TARGET_URL=postgresql://.../agriculture_restore ops/backup/pg-restore.sh <file.dump>
#
# The target database must exist and should be empty. Restoring over the live database
# is deliberately not supported: restore next to it, verify, then switch DATABASE_URL.
set -euo pipefail

FILE="${1:?usage: pg-restore.sh <file.dump>}"
: "${TARGET_URL:?TARGET_URL is required (an empty database)}"

if [ -f "$FILE.sha256" ]; then
  ( cd "$(dirname "$FILE")" && sha256sum -c "$(basename "$FILE").sha256" )
fi

EXISTING="$(psql "$TARGET_URL" -Atc "select count(*) from pg_tables where schemaname='public'")"
if [ "$EXISTING" != "0" ]; then
  echo "target database is not empty ($EXISTING tables); refusing to restore" >&2
  exit 1
fi

pg_restore --no-owner --no-privileges --exit-on-error --dbname="$TARGET_URL" "$FILE"

# Verification: migrations recorded, core tables present, row counts printed for review.
psql "$TARGET_URL" -v ON_ERROR_STOP=1 -Atc "select 'migrations', count(*) from __diesel_schema_migrations"
for t in '"user"' farms stock soil_data jobs schedules audit_logs; do
  psql "$TARGET_URL" -v ON_ERROR_STOP=1 -Atc "select '$t', count(*) from $t"
done
# Print host/database only: never echo credentials.
echo "restore ok into ${TARGET_URL##*@}"
