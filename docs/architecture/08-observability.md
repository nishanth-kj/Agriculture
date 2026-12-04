# Observability

> Part of [#44](https://github.com/nishanth-kj/Agriculture/issues/44). Updated 2026-11-30.

## Logs

- Plain text by default: one line per event and one access line per request, `[GET] /path -> 200 (3ms) rid=<request id>` (`utils/logger_util.rs`). `LOG_FORMAT=json` (set in docker-compose) emits one JSON object per line for log collectors.
- **Access log:** one line per request, emitted when the TracingLogger span closes.
  - Fields: `request_id`, `http.method`, `http.route`, `http.status_code`,
    `http.client_ip`, `time.busy` / `time.idle`.
  - Example: `"message":"close","span":{"request_id":"…","http.route":"/api/v1/farms/{farm_id}/inventory","http.status_code":200}`
- **Request id:** generated per request and returned as `x-request-id`. Clients and
  support quote it.
- **Jobs:** each attempt runs in a `job` span (`job_id`, `job_type`, `attempt`). Events:
  `job started`, `job attempt failed` (with the error), `job finished` (with the status).
- **Django:** `internal` logger lines `inference ok task=… ms=…`,
  `inference unavailable …`, `invalid model output …`.

### Redaction policy

| Never logged | Why |
| --- | --- |
| Request and response bodies (passwords, soil data, chat text) | Personal and farm data; credentials |
| `Authorization` headers, cookies, tokens | Credentials |
| LLM prompts and responses | Farmer data (SEC-07) |
| Database URLs with credentials | Scripts print host and database only |

- Errors returned to clients as 500 are logged with their internal detail. Diesel and
  database errors never include parameter values.
- Logged identifiers are user ids, farm ids, job ids and request ids only.

## Metrics

`GET /metrics` (Prometheus text format; `METRICS_TOKEN` protects it when set):

| Metric | Type | Meaning |
| --- | --- | --- |
| `agri_http_responses_total{class}` | counter | Responses by status class (2xx, 3xx, 4xx, 5xx) |
| `agri_jobs{job_type,status}` | gauge | Jobs per type and status, read from PostgreSQL at scrape time, so it covers every worker |
| `agri_jobs_oldest_pending_seconds` | gauge | Age of the oldest due `PENDING` job (queue health) |
| `agri_inline_jobs_completed_total` / `_failed_total` | counter | `?wait=true` outcomes on this API instance |
| `agri_sync_fallbacks_total` | counter | `?wait=true` requests that became 202 |
| `agri_login_rate_limited_total` | counter | Rejected login and register attempts |

## Health

- `/health/live`: the process is up. Use it for container restarts.
- `/health/ready`: PostgreSQL is reachable (503 otherwise). Use it for load-balancer
  membership.
- `ai`: `/internal/v1/health/`.

## Alerts and dashboards

- Alert rules: [ops/monitoring/alerts.yml](../../ops/monitoring/alerts.yml). Each one
  links to [runbooks/incidents.md](../runbooks/incidents.md).
- Suggested dashboard panels: request rate by class, 5xx ratio, jobs by status (stacked),
  oldest pending age, sync fallbacks, and login rate-limits.

## Not yet implemented

- Distributed tracing across api → ai (OpenTelemetry export). The request id is already
  propagated in logs, so cross-service correlation works by id today.
- Latency histograms. Latency is in the access logs (`time.busy`); add a histogram if
  SLO alerts on latency are needed.
