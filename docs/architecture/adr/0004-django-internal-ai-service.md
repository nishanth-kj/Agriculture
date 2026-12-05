# ADR-0004: Django becomes an internal AI/ML service

- Status: Proposed
- Date: 2026-11-30
- Issues: #41

## Context

Django serves public, unauthenticated inference endpoints and HTML forms, with `CORS_ALLOW_ALL_ORIGINS`
and `ALLOWED_HOSTS=['*']`. Gemini is called from both Django and Next.js. Unused heavy dependencies
(Flask, FastAPI, uvicorn, and torch/transformers for GPT-2) inflate the image.

## Decision

- Django exposes only `/internal/v1/infer/{task}` and `/internal/v1/health`. They are reachable only on
  the private network and authenticated with a service token (HMAC, or mTLS in production).
- Tasks: `crop.recommend`, `crop.yield`, `soil.fertility`, `pest.diagnose`, `advisor.yield_narrative`,
  `assistant.reply`. Each has a versioned JSON Schema shared with Rust in `contracts/ai/*.schema.json`.
- Every response includes `model_id`, `model_version`, `confidence` (where meaningful), `limitations[]`
  and `source`, so the UI can disclose uncertainty.
- All LLM provider calls (Gemini) move here. Next.js and Rust never call providers directly.
- The same task handler runs from the HTTP endpoint (sync fallback) and from the queue worker (async),
  so both paths return equivalent results.
- Remove the HTML form views, the GPT-2 path and the Flask/FastAPI/uvicorn dependencies. Save the soil
  scaler as an artifact instead of refitting it from CSV at runtime.

## Consequences

- The Django image shrinks and starts faster, and the public attack surface goes away.
- Model artifacts should move out of git (Git LFS or object storage); tracked in the backlog.
