# API Guide

The platform has one public API: the Rust service in [`api/`](../api), under `/api/v1`.
The full, always-current reference is generated from the code:

- OpenAPI 3.1: `GET /api/v1/openapi.json`
- Swagger UI: `GET /api/v1/docs`
- TypeScript types: [web/lib/api-schema.ts](../web/lib/api-schema.ts) (generated; CI checks it)

This guide explains the concepts you need before reading the reference. The Django
service is internal only ([contracts/ai-internal-v1.md](contracts/ai-internal-v1.md));
its old public routes still work during the migration but are not part of this API.

Base URL in local development: `http://localhost:4000`.

## Conventions

| Topic | Rule |
| --- | --- |
| Versioning | Breaking changes go to a new prefix (`/api/v2`). Additive changes (new fields, endpoints) can appear in `/api/v1` at any time, so clients must ignore unknown fields. |
| JSON | `snake_case` fields. Money is a decimal string with 2 places (`"19.50"`). Legacy-table timestamps are Unix seconds; platform tables (farms, jobs, schedules) use RFC 3339. |
| Pagination | `?limit=1..100` (default 20) and `?offset=`. Response: `{ items, total, limit, offset }`. |
| Envelope & errors | Every JSON response is `{ status, data, error }`: `status: 1` with `data` on success (`data: null` for empty actions), `status: 0` with `error: { errorCode, errorMessage, field }` on failure. Internal details are never returned. Quote the `x-request-id` response header when reporting a problem. |
| Health | `GET /health/live` (process up), `GET /health/ready` (PostgreSQL reachable, otherwise 503). These sit outside `/api/v1`. |

## Authentication

```http
POST /api/v1/auth/register   { "name": "Asha", "email": "asha@example.com", "password": "at-least-8-chars" }
POST /api/v1/auth/login      { "identifier": "asha@example.com", "password": "..." }
```

Both return `data: { token, token_type: "Bearer", expires_in, user }` and also set an HttpOnly
`token` cookie (`SameSite=Strict`).

- **Browsers** rely on the cookie and send requests with `credentials: "include"`.
- **Mobile apps and scripts** send `Authorization: Bearer <token>`.

Registration creates the account and a default farm the user owns.

- `POST /api/v1/auth/logout` revokes **every** token issued to the user so far. It is also
  done automatically on password change and account deactivation.
- Login is rate-limited per IP address and per identifier, and returns 429 when the limit
  is exceeded.
- Wrong password and unknown account produce the same 401 response.

## Farms and roles

Almost everything belongs to a farm. A user's farms and their role on each are listed by
`GET /api/v1/me`.

| Action | farm_owner | farm_manager | agronomist | field_worker |
| --- | :-: | :-: | :-: | :-: |
| View farm, inventory, tests, predictions, jobs, dashboard | ✓ | ✓ | ✓ | ✓ |
| Manage inventory | ✓ | ✓ | | |
| Run AI analyses (jobs) | ✓ | ✓ | ✓ | |
| Manage schedules, edit farm | ✓ | ✓ | | |
| Add or remove members, archive farm | ✓ | | | |

- Platform administrators (global `ADMIN` role) can access every farm.
- A farm you are not a member of returns **404**, not 403, so farm ids cannot be probed.
- Members can always remove themselves. A farm must keep at least one owner (409).

## AI analyses are jobs

Soil fertility, crop recommendation, crop-yield advice, pest diagnosis and assistant chat
all run as **durable jobs**. `GET /api/v1/jobs/types` lists them.

```http
POST /api/v1/jobs?wait=true
Idempotency-Key: 6f1c...           (optional but recommended)
{ "job_type": "soil_fertility", "farm_id": 1,
  "input": { "N": 90, "P": 42, "K": 43, "pH": 6.5, "EC": 0.5, "OC": 0.7, "S": 10,
             "Zn": 0.8, "Fe": 1.5, "Cu": 0.9, "Mn": 0.6, "B": 0.4 } }
```

| Response | Meaning |
| --- | --- |
| `200` + `status: COMPLETED` | Finished inline (`wait=true` and capacity was free). |
| `200` + `status: FAILED` | The input was rejected by the model service; it will not be retried. |
| `202` + `status: PENDING` | Queued. Poll `GET /api/v1/jobs/{id}` (every 1–2 s, back off). |

- Results look the same whichever path ran them: `result.output` holds the model output
  and `result.model` names the model. Some types also store a record, such as a soil
  test (`result.soil_test_id`) or a crop prediction (`result.crop_prediction_id`).
- **Idempotency:** repeating a request with the same `Idempotency-Key` returns the same
  job. Reusing a key with a different body is a 409. Mobile clients reuse the key when
  they retry after a lost response.
- **Retries:** transient failures (AI service down, timeouts) retry with exponential
  backoff. After `max_attempts` the job becomes `DEAD`. `PENDING` jobs can be cancelled
  with `POST /api/v1/jobs/{id}/cancel`.
- `crop_yield` accepts `soil_test_id`. The API attaches that soil test's values
  server-side, and only from the same farm.

## Schedules and notifications

`POST /api/v1/farms/{farm_id}/schedules` creates a recurring job:

- Uses a 5-field cron expression in UTC. Use names for day-of-week, e.g.
  `"0 6 * * MON-FRI"`.
- Currently only `reminder` jobs can be scheduled.
- A reminder notifies the farm's members, who read it at `GET /api/v1/me/notifications`.
- If the scheduler was down, only the most recent missed occurrence fires.

## Examples

```bash
API=http://localhost:4000/api/v1
TOKEN=$(curl -s $API/auth/login -H 'content-type: application/json' \
  -d '{"identifier":"asha@example.com","password":"..."}' | jq -r .data.token)
FARM=$(curl -s $API/me -H "authorization: Bearer $TOKEN" | jq '.data.farms[0].farm_id')

curl -s "$API/farms/$FARM/inventory?limit=10" -H "authorization: Bearer $TOKEN"
curl -s -X POST "$API/farms/$FARM/inventory" -H "authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' \
  -d '{"name":"Urea","quantity":10,"location":"Shed","cost":19.5,"selling_price":29.5}'
```

Web ([web/lib/api-client.ts](../web/lib/api-client.ts)). Components call the API directly;
paths are relative to `/api/v1`, which Next.js forwards to the Rust API, and `data` is
returned unwrapped:

```ts
const page = await apiClient.get<Page<InventoryItemDto>>(`/farms/${farmId}/inventory?limit=10`);
const job = await apiClient.post<JobDto>("/jobs?wait=true", { job_type: "soil_fertility", farm_id, input });
```

Android: `com.example.agriculture.api.AgriApiClient` plus `OfflineQueue`. See
[mobile/android](../mobile/android).

## Operational endpoints

- `GET /metrics`: Prometheus metrics. Requires `Authorization: Bearer $METRICS_TOKEN` when
  that variable is set.
- `GET /api/v1/admin/*`: workers, dashboard and audit log. Platform admins only.
