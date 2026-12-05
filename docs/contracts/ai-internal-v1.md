# Internal AI service contract — v1

> Caller: Rust API / agriculture-api worker only. Implementation: [ai/internal](../../ai/internal).
> Rust side: [api/src/services/jobs](../../api/src/services/jobs). Tests on both sides pin this
> contract (`ai/internal/tests.py`, `api/src/services/jobs/*` unit tests, `tests/api_test.rs`).

## Transport and authentication

- Base URL: `AI_SERVICE_URL` (compose: `http://ai:8000`).
- Every request sends `X-Service-Token: <AI_SERVICE_TOKEN>`. The service compares it in
  constant time. **Fails closed:** if the service has no token configured, every call
  gets 403.
- `POST /internal/v1/infer/<task>/` takes a JSON body. Unknown fields are rejected (400).
- `GET /internal/v1/models/` returns model metadata (token required).
- `GET /internal/v1/health/` is unauthenticated liveness.

## Response envelope

```json
{ "result": { ... task output ... }, "model": { "name": "soil_fertility_dl", "version": "1.0.0" } }
```

Rust stores it as `jobs.result = { "output": result, "model": model }`, plus per-type
fields such as `soil_test_id`.

## Status codes and retry semantics

| Status | Meaning | Rust job outcome |
| --- | --- | --- |
| 200 | Success | `COMPLETED` |
| 400 | Input violates the contract | `FAILED` (permanent, no retry) |
| 401 / 403 | Token missing, wrong, or not configured | `FAILED` (configuration error) |
| 502 | Model produced unusable output (e.g. LLM JSON invalid) | retry with backoff, then `DEAD` |
| 503 | Model or provider unavailable (artifact missing, LLM key missing, provider error) | retry with backoff, then `DEAD` |
| timeout / connection error | — | retry with backoff, then `DEAD` |

## Tasks

| Task | Input | Output |
| --- | --- | --- |
| `soil-fertility` | `N P K pH EC OC S Zn Fe Cu Mn B` (numbers; pH 0–14, others ≥ 0) | `fertility_class` (`Less Fertile`/`Fertile`/`Highly Fertile`), `confidence` |
| `crop-recommendation` | `N P K ph` | `predicted_crop`, `recommended_fertilizer` |
| `crop-yield` | `crop season state area_hectares`, optional `custom_question` (≤ 500), `soil_test_id`, `soil_health` (12 soil fields, attached by Rust) | `response` (text; Rust parses `Yield/ha`, `Total Yield`, `Profitability`, `Techniques`) |
| `pest-diagnosis` | `message` (≤ 2000), `crop_type`, `location`, optional `observed_symptoms[]` (≤ 20), `growth_stage`, `weather` | `prediction`, `confidence_level` (`High`/`Medium`/`Low`), `prevention_methods[]`, `treatment_options[]` |
| `assistant-chat` | `message` (≤ 2000), optional `history[]` of `{role: user|assistant, content}` (≤ 20) | `reply` |

## Change policy

- Additive output fields are allowed. The Rust side ignores unknown fields.
- Changing or removing an input or output field requires `/internal/v2/`. Run both
  versions until every worker is upgraded.
- Retraining a model changes its `version` in `ai/internal/models_registry.py` and its hash
  in `ai/model_checksums.json` (see [../ai-models.md](../ai-models.md)).
