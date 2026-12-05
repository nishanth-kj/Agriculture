# Observability

> Part of [#44](https://github.com/nishanth-kj/Agriculture/issues/44). Updated 2026-12-05.

## Logs

- Plain text by default: one line per event and one access line per request, `[GET] /path -> 200 (3ms) rid=<request id> trace=<trace id>` (`utils/logger_util.rs`). `LOG_FORMAT=json` (set in docker-compose) emits one JSON object per line for log collectors.
- **Access log:** one line per request, emitted when the TracingLogger span closes.
  - Fields: `request_id`, `http.method`, `http.route`, `http.status_code`,
    `http.client_ip`, `time.busy` / `time.idle`.
  - Example: `"message":"close","span":{"request_id":"…","http.route":"/api/v1/farms/{farm_id}/inventory","http.status_code":200}`
- **Request id:** generated per request and returned as `x-request-id`. Clients and
  support quote it.
- **Trace context (W3C `traceparent`):** an incoming `traceparent` is continued (same
  trace id), otherwise a new trace starts. It is returned on every response, written to the
  access line as `trace=`, and forwarded to the AI service on inline (`?wait=true`) calls,
  so web, API and AI logs join on one trace id (`utils/trace_context.rs`).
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

- Incident handling: [runbooks/incidents.md](../runbooks/incidents.md).
- Suggested dashboard panels: request rate by class, 5xx ratio, jobs by status (stacked),
  oldest pending age, sync fallbacks, and login rate-limits.

## Latency

`/metrics` exposes Prometheus histograms (buckets 5 ms to 30 s):

- `agri_http_request_duration_seconds`: every HTTP request.
- `agri_ai_request_duration_seconds`: every call to the AI service.

Example p95 alert: `histogram_quantile(0.95, rate(agri_http_request_duration_seconds_bucket[5m])) > 1`.

## Not implemented

- Export to a tracing backend (OpenTelemetry/OTLP). Trace ids are already in every log line;
  add an exporter only when a collector is deployed.
