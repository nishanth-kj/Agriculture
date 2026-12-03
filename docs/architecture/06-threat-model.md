# Threat Model

> Scope: the target architecture in [02-target-architecture.md](02-target-architecture.md)
> as implemented on `epic/34-platform-modernization`. Method: STRIDE per trust boundary.
> Part of [#37](https://github.com/nishanth-kj/Agriculture/issues/37). Updated 2026-12-03.

## Assets

1. **Farm data:** inventory and finances, soil tests, predictions, members.
2. **Accounts and credentials:** password hashes, tokens.
3. **Paid AI capacity:** the Gemini key and inference compute.
4. **Integrity of advice:** model artifacts and prompts. Wrong advice can cost a harvest.
5. **Audit trail.**

## Trust boundaries

```text
Internet ──► [web] ──► [Rust API] ──► PostgreSQL
   │                     │  ▲
   └─► [Rust API]        ▼  │ (private network, service token)
       (Android)       [ai / Django] ──► Gemini
```

## STRIDE

| Threat | Where | Mitigation (implemented) | Residual / follow-up |
| --- | --- | --- | --- |
| **S**poofing a user | login | Argon2id (bcrypt accepted and upgraded); identical 401 for unknown user and wrong password, plus a dummy verify against timing attacks; per-IP and per-identifier rate limit (`login`, `register`, `change_password`); expired/revoked/wrong-secret JWTs rejected via `token_version` | No MFA. Rate limits are per instance (fine for ≤ a few replicas) |
| Spoofing the API to Django | `/internal/v1/*` | Shared `X-Service-Token`, constant-time compare, fail-closed when unset (verified by Django contract tests & Rust `HttpAiClient` header test) | Network isolation in production (no public port for `ai`) is a deployment step; legacy public routes remain until P10 |
| **T**ampering with farm data across tenants (IDOR) | every farm route | `authorize()` on every call, then every query filters on `farm_id`; non-members get 404; role downgrades and member removals take effect immediately | Cross-farm integration tests cover inventory, jobs, soil tests, crop predictions, schedules, dashboard, and members; keep adding cross-farm tests for new endpoints |
| Tampering with model artifacts | ai | SHA-256 manifest verified before unpickle or load (SEC-10) | Pickle remains unsafe if the manifest itself is changed by an attacker with repo write access; code review covers that |
| Tampering with job results by a stale worker | queue | Fenced completion (`locked_by` + `RUNNING`) inside a row lock | — |
| **R**epudiation | admin and member actions | `audit_logs` written in the same transaction (actor, action, entity, farm, request id) | No tamper-evidence (hash chain) on the audit table |
| **I**nformation disclosure in errors | API | problem+json; internal errors logged server-side only; generic 500 to clients | — |
| Information disclosure in logs | all | No request bodies logged; Django no longer prints prompts (SEC-07); custom `Debug` on `AppConfig`/`JwtKeys` and `redact_sensitive` mask DB passwords, JWT secrets, service tokens, and Bearer tokens | Formal redaction policy: [08-observability.md](08-observability.md#redaction-policy) |
| Disclosure of API keys | web | data.gov.in key moved server-side (SEC-04); Gemini only in `ai` once the proxy is on | Rotate the previously exposed key ([runbooks/secrets.md](../runbooks/secrets.md)) |
| Token theft (XSS) | web | HttpOnly, SameSite=Strict, Secure cookie; `Cache-Control: no-store` on auth responses; `X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`, `Permissions-Policy` | 7-day tokens; see deviations below |
| **D**enial of service through expensive AI calls | jobs | Jobs are queued (workers bound the concurrency); inline path behind a semaphore + deadline; JSON body limit 256 KB; input size limits | No per-user job quota yet: add before opening registration widely |
| DoS on login | auth | Token bucket per IP and per identifier (`register`, `login`, `change_password`); `/metrics` protected by `METRICS_TOKEN` when configured | — |
| **E**levation of privilege | roles | Single permission matrix (`farm_action_allowed`) with unit tests; admin-only routes call `require_admin`; worker accounts cannot add members | — |
| Prompt injection | LLM tasks | User text is delimited and labelled as data; outputs are validated and normalized (pest JSON) | LLM output is advice, never executed |
| CSRF | cookie-authenticated writes | `SameSite=Strict` cookie; JSON-only bodies; restrictive CORS (`*` rejected at startup) | Add a CSRF token if `SameSite` must ever be relaxed |

## Deviations from ADR-0002 (tracked)

- Access tokens are HS256 with a 7-day lifetime, compatible with the legacy Next.js
  tokens during the migration. Revocation happens through `token_version`, checked on
  every request.
- ADR-0002 calls for 15-minute EdDSA access tokens plus rotating refresh tokens. These
  are planned for after cutover (P10), once legacy token compatibility is no longer
  needed.
- No `organization` layer yet. Farms are the tenancy unit; see ADR-0002's implementation
  notes.
