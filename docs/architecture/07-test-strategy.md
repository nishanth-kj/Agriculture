# Test Strategy and Quality Gates

> Part of [#45](https://github.com/nishanth-kj/Agriculture/issues/45). Updated 2026-11-30.

## Test matrix

| Layer | What | Where | Runs in CI | Count |
| --- | --- | --- | --- | --- |
| Rust unit | validators, permission matrix, password/JWT, backoff and failure transitions, cron, parsers, metrics rendering | `api/src/**` `#[cfg(test)]` | ✓ | 46 |
| Rust HTTP (no DB) | health, readiness 503, OpenAPI, problem+json, 404 | `api/tests/health_test.rs` | ✓ | 7 |
| Rust integration (real PostgreSQL, one throwaway database per test) | auth lifecycle, legacy bcrypt upgrade, cross-farm isolation, role matrix, inventory, jobs (inline, async, idempotent, permanent and retryable failures), crop yield with soil from the same farm only, schedules, admin, audit, metrics | `api/tests/api_test.rs` | ✓ | 6 scenario tests |
| Queue concurrency | 60 jobs × 8 concurrent claimers with zero duplicates; lease expiry and fencing; backoff to dead letter; worker drain; two schedulers never double-fire | `api/tests/queue_test.rs` | ✓ | 5 |
| Schema gate | Diesel baseline equals the Drizzle schema (`pg_dump` diff) | `api/scripts/schema-diff.sh` | ✓ | — |
| Contract (Django) | auth fail-closed, envelope, validation, 503/502 mapping, LLM JSON normalization, prompt delimiting, artifact checksums and tamper refusal | `ai/internal/tests.py` | ✓ | 15 |
| Contract (web) | generated types equal the API's OpenAPI | `web/scripts/gen-api-types.mjs --check` | ✓ | — |
| Web unit | legacy-shape mappers | `web/lib/api/v1/legacy.test.ts` | ✓ | 5 |
| Android unit | client auth, problems, 401 handling, idempotent offline replay | `mobile/android/app/src/test` | ✓ | 4 |
| Load | read/write mix with p95 and error budgets | `ops/load/load.mjs` | manual / pre-release | — |
| Dependency audit | cargo-audit, npm audit, pip-audit | CI `security` job (weekly + PR, report-only) | ✓ | — |

## Gates

A pull request merges only when all of these pass:

- `cargo fmt --check`, `cargo clippy -D warnings`, and every Rust test, against PostgreSQL
  in CI.
- Schema gate, OpenAPI smoke test, and the web contract drift check.
- Django `check` plus the contract tests; `uv lock --check`.
- Web `tsc`, `lint` and unit tests; Android unit tests.

Before a release, additionally ([../release.md](../release.md)):

- Load test against a staging deployment with the release build. Budget: p95 < 300 ms
  and errors < 1% at 20 virtual users.
- Backup and restore drill when a migration is included.

## Rules for new code

- A new endpoint gets an HTTP integration test for authorization: a non-member gets 404,
  a member whose role lacks the permission gets 403, and the permitted role gets 2xx.
- A new job type gets a validation unit test and an integration test with `FakeAi`.
- A bug fix comes with a test that fails without the fix.
- Tests never touch a shared database. Use `TestDb`, which creates and drops a database
  per test.

## Baseline numbers (2026-11-30, debug build, laptop, local PostgreSQL 18)

`node ops/load/load.mjs http://127.0.0.1:4082 20 15` gave 644 req/s and overall p95
44 ms, with 0 errors in 9,675 requests.

## Not yet covered

- Browser end-to-end tests (Playwright) for the farmer journeys. They need a full web
  install, so they are planned in CI rather than locally.
- Android instrumentation tests on an emulator.
