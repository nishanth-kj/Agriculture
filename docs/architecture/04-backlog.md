# Security and Technical-Debt Backlog

> Prioritized findings from the [current-state audit](01-current-state.md). P0 = fix before anything else ships.
> Status updated 2026-11-30.

## Security

| ID | Pri | Finding | Evidence | Fix |
| --- | --- | --- | --- | --- |
| SEC-01 | P0 ✅ fixed | Any authenticated user can list, create and deactivate workers; the route checks only that a token exists, not the ADMIN role | [web/app/api/admin/workers/route.ts](../../web/app/api/admin/workers/route.ts) | Require ADMIN (later: `farm.members.manage`) |
| SEC-02 | P0 ✅ fixed | Inventory delete is not scoped to the owner, so any user can soft-delete another user's stock by id (IDOR) | [web/services/stock.service.ts:107](../../web/services/stock.service.ts#L107) | Add `userId` to the `WHERE` clause |
| SEC-03 | P0 🟡 internal API authenticated (P5); CORS/hosts env-driven; legacy public routes close in P10 | Django inference endpoints are public and unauthenticated, with `CORS_ALLOW_ALL_ORIGINS=True` and `ALLOWED_HOSTS` containing `*`; they proxy paid Gemini calls | [api/agri_backend/settings.py:27](../../ai/agri_backend/settings.py#L27) | Restrict origins and hosts now; internal-only in P5 |
| SEC-04 | P0 ✅ fixed (rotate the old key) | The data.gov.in API key is shipped to browsers via `NEXT_PUBLIC_DATA_GOV_API_KEY` | [web/app/dashboard/farmer/page.tsx:110](../../web/app/dashboard/farmer/page.tsx#L110) | Proxy server-side; rotate the key |
| SEC-05 | P1 ✅ fixed | Insecure default `SECRET_KEY` fallback | [api/agri_backend/settings.py:23](../../ai/agri_backend/settings.py#L23) | Fail at startup when unset |
| SEC-06 | P1 ✅ fixed | Next.js CORS helper sends `Allow-Origin: *` together with `Allow-Credentials: true` | [web/lib/cors.ts:5](../../web/lib/cors.ts#L5) | Use an explicit origin allow-list |
| SEC-07 | P1 ✅ fixed | Full prompts and LLM responses (farmer data) are printed to stdout | [api/predictor/views.py:94](../../ai/predictor/views.py#L94) | Structured logging with redaction |
| SEC-08 | P1 ✅ revocable via token_version; short-lived + refresh tokens deferred to P10 | 7-day non-revocable JWT, no refresh or rotation | [web/lib/auth.ts](../../web/lib/auth.ts) | [ADR-0002](adr/0002-authn-authz.md) |
| SEC-09 | P2 ✅ fixed | `/debug-env` page exposed in production | `web/app/debug-env/page.tsx` | Delete or restrict to development |
| SEC-10 | P2 ✅ SHA-256 manifest verified before load | Pickle model loading: unsafe if artifacts are ever user-supplied or fetched remotely | [api/utils/models.py](../../ai/utils/models.py) | Checksums for artifacts; safer formats where possible |

## Correctness bugs

| ID | Pri | Finding | Evidence |
| --- | --- | --- | --- |
| BUG-01 | P0 ✅ fixed | Crop-yield model path uses `crop_yield/models` but the files are in `CropYield/models`. It works on case-insensitive Windows and **fails on Linux** (Docker, Render) | [api/crop_yield/views.py:64](../../ai/crop_yield/views.py#L64) |
| BUG-02 | P1 ✅ fixed | Django `/soil/` form posts to `/api/soil/`, which does not exist (the route is `/api/soil-fertility/`) | [api/soil_fertility/views.py:14](../../ai/soil_fertility/views.py#L14) |
| BUG-03 | P1 ✅ fixed (absolute path + checksum) | Soil scaler is refit from a CSV at runtime using a CWD-relative path; it breaks when the working directory differs and can drift from training | [api/soil_fertility/views.py:50](../../ai/soil_fertility/views.py#L50) |
| BUG-04 | P2 open: documented in ai-models.md; needs a model change | Crop recommendation accepts temperature, humidity and rainfall but ignores them, so the result implies more context than it uses | [api/crop_rf/views.py](../../ai/crop_rf/views.py) |
| BUG-05 | P2 ✅ fixed | Pest JSON is extracted with a non-greedy regex that stops at the first `}`, so nested JSON fails | [api/predictor/views.py](../../ai/predictor/views.py) |
| BUG-06 | P2 ✅ fixed | `ModelService` returns `None` on load failure and callers then call `.predict` on `None` | [api/utils/models.py](../../ai/utils/models.py) |

## Technical debt

| ID | Pri | Item |
| --- | --- | --- |
| TD-01 | P0 ✅ fixed | `npm postinstall` runs migrations **and seed** against `DATABASE_URL` ([web/package.json](../../web/package.json)) |
| TD-02 | P1 ✅ CI + tests in all codebases | No CI and no meaningful tests in any of the three codebases |
| TD-03 | P1 🟡 Gemini only in Django when RUST_API_URL is on; legacy code removed in P10 | Gemini integration duplicated in Next.js and Django with different prompts |
| TD-04 | P1 🟡 Python deps removed; web @xenova/LangChain removal pending | Unused heavy dependencies: Flask, FastAPI, uvicorn, torch + transformers (GPT-2 only), `@xenova/transformers` (3B model in a web process), LangChain |
| TD-05 | P2 open | Three UI kits (shadcn/Radix, NextUI, MUI) plus two icon sets and two date libraries |
| TD-06 | P2 🟡 checksummed; move to artifact storage later | 17 model and dataset binaries committed to git |
| TD-07 | P2 🟡 native API client + offline outbox; screens still WebView | Android app is a WebView pointing at an emulator loopback URL |
| TD-08 | P2 🟡 new tables use timestamptz and text enums | Epoch `bigint` timestamps; status ints instead of enums |
| TD-09 | P2 ✅ docs/api.md rewritten | `docs/api.md` claims JWT auth on Django, which does not exist |
