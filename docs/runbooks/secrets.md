# Runbook: Secrets and rotation

Secrets live only in the deployment environment (or local, git-ignored `.env` files).
Never put them in images, the repository, `NEXT_PUBLIC_*` variables or logs.

| Secret | Rotation procedure | Effect |
| --- | --- | --- |
| `JWT_SECRET` | Set a new value on api and worker at the same time | Every session ends; users log in again |
| `AI_SERVICE_TOKEN` | Set the new value on `ai` and on `api`/`worker` together, `ai` first; in-flight jobs retry | Brief 401/403 → jobs retry, nothing lost |
| `SECRET_KEY` (Django) | Change and restart `ai` | None for the internal API (stateless) |
| `GEMINI_API_KEY` | Rotate in Google AI Studio, update `ai` | LLM tasks 503 → retry during the switch |
| `DATA_GOV_API_KEY` | Rotate at data.gov.in, update `api` | Market prices briefly unavailable |
| `METRICS_TOKEN` | Update `api` and the Prometheus scrape config | Scrape gap |
| Database password | Rotate in PostgreSQL, update `DATABASE_URL` everywhere | Restart services |

## Single-user revocation

- Logout or a password change bumps the user's `token_version`, which invalidates all of
  their tokens.
- An admin deactivating a worker does the same.
- To force it manually:

```sql
UPDATE "user" SET token_version = token_version + 1 WHERE id = <id>;
```

## Pending actions from the audit

- **Rotate the data.gov.in key.** It was shipped to browsers as
  `NEXT_PUBLIC_DATA_GOV_API_KEY` (SEC-04) and must be treated as public. The new key goes
  in `DATA_GOV_API_KEY`, which is server-side only.
- **Revoke the old Gemini keys.** They were committed in 2025 and January 2026 and are still in
  the public history, so the secret scan in CI fails until they are dealt with. Delete them in
  Google AI Studio first; removing them from the history does not make them safe.
- Rotate any other key that was ever committed. `git log -p` searches for `API_KEY` and `SECRET`
  are a good start.
