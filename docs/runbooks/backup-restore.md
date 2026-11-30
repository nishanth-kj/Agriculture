# Runbook: Backup and restore

PostgreSQL holds everything stateful: domain data, jobs, schedules, notifications and the
audit log. Model artifacts are in git and container images. Backing up PostgreSQL is
therefore a full backup.

## Backup

```bash
DATABASE_URL=postgresql://... BACKUP_RETENTION_DAYS=14 ops/backup/pg-backup.sh /var/backups/agriculture
```

- Writes `agriculture-<UTC>.dump` (`pg_dump -Fc`) and a `.sha256` file, and checks that
  the archive contains the core tables.
- Schedule it daily, for example with cron or a CI schedule, and copy the files
  off-machine (object storage).
- Before every deploy that runs migrations, take an extra backup.
- Targets: **RPO 24 h** with daily dumps. Add WAL archiving or managed point-in-time
  recovery to get minutes. **RTO 1 h**, measured by the drill below.

## Restore

Restore next to the live database, verify, then switch over. Never restore over the
live database.

```bash
createdb agriculture_restore
TARGET_URL=postgresql://.../agriculture_restore ops/backup/pg-restore.sh /var/backups/agriculture/agriculture-<UTC>.dump
```

The script verifies the checksum, refuses a non-empty target, restores, and prints the
migration count and per-table row counts. Compare those with the live database or the
last known values. Then point `DATABASE_URL` at the restored database and restart api,
worker and web.

After a restore:

- `RUNNING` jobs from the backup moment are recovered by the lease sweeper automatically.
- Tokens issued after the backup was taken are still valid, as long as `JWT_SECRET` is
  unchanged and the user's `token_version` in the backup matches.

## Quarterly drill

1. Restore the latest backup into a scratch database with the command above.
2. Start an API against it (`RUN_MIGRATIONS=false`) and run the smoke steps from
   [deploy.md](deploy.md).
3. Record the restore duration and any problems in the release notes.

Last verified: 2026-11-30, against local PostgreSQL 18. The backup/restore round trip
succeeded, and the script refused a second restore into the now non-empty database.
