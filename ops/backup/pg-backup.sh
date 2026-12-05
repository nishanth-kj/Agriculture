#!/usr/bin/env bash
# Logical backup of the platform database (#46). PostgreSQL is the only stateful
# component (domain data, jobs, schedules, audit log), so this is the whole backup.
#
#   DATABASE_URL=postgresql://... ops/backup/pg-backup.sh [backup-dir]
#
# Writes <dir>/agriculture-<UTC timestamp>.dump (custom format, compressed) plus a
# .sha256 file, then deletes dumps older than BACKUP_RETENTION_DAYS (default 14).
set -euo pipefail

: "${DATABASE_URL:?DATABASE_URL is required}"
DIR="${1:-${BACKUP_DIR:-./backups}}"
RETENTION_DAYS="${BACKUP_RETENTION_DAYS:-14}"
mkdir -p "$DIR"

STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
FILE="$DIR/agriculture-$STAMP.dump"

pg_dump --format=custom --compress=6 --no-owner --no-privileges \
  --file="$FILE.partial" "$DATABASE_URL"
mv "$FILE.partial" "$FILE"
( cd "$DIR" && sha256sum "$(basename "$FILE")" > "$(basename "$FILE").sha256" )

# Sanity check: the archive must list the core tables.
for t in jobs farms stock user; do
  pg_restore --list "$FILE" | grep -q "TABLE public $t " || { echo "backup missing table $t" >&2; exit 1; }
done

find "$DIR" -name 'agriculture-*.dump*' -type f -mtime "+$RETENTION_DAYS" -delete
echo "backup ok: $FILE ($(du -h "$FILE" | cut -f1))"
