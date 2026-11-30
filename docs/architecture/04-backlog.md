# Security and Technical-Debt Backlog

> Prioritized findings from the [current-state audit](01-current-state.md). P0 = fix before anything else ships.

## Security

| ID | Pri | Finding | Evidence | Fix |
|---|---|---|---|---|
| SEC-01 | P0 ✅ fixed | Any authenticated user can list, create and deactivate workers; the route checks only that a token exists, not the ADMIN role | [web/app/api/admin/workers/route.ts](../../web/app/api/admin/workers/route.ts) | Require ADMIN (later: `farm.members.manage`) |
| SEC-02 | P0 ✅ fixed | Inventory delete is not scoped to the owner, so any user can soft-delete another user's stock by id (IDOR) | [web/services/stock.service.ts:107](../../web/services/stock.service.ts#L107) | Add `userId` to the `WHERE` clause |
| SEC-03 | P0 | Django inference endpoints are public and unauthenticated, with `CORS_ALLOW_ALL_ORIGINS=True` and `ALLOWED_HOSTS` containing `*`; they proxy paid Gemini calls | [api/agri_backend/settings.py:27](../../api/agri_backend/settings.py#L27) | Restrict origins and hosts now; internal-only in P5 |
| SEC-04 | P0 | The data.gov.in API key is shipped to browsers via `NEXT_PUBLIC_DATA_GOV_API_KEY` | [web/app/dashboard/farmer/page.tsx:110](../../web/app/dashboard/farmer/page.tsx#L110) | Proxy server-side; rotate the key |
| SEC-05 | P1 | Insecure default `SECRET_KEY` fallback | [api/agri_backend/settings.py:23](../../api/agri_backend/settings.py#L23) | Fail at startup when unset |
| SEC-06 | P1 | Next.js CORS helper sends `Allow-Origin: *` together with `Allow-Credentials: true` | [web/lib/cors.ts:5](../../web/lib/cors.ts#L5) | Use an explicit origin allow-list |
| SEC-07 | P1 | Full prompts and LLM responses (farmer data) are printed to stdout | [api/predictor/views.py:94](../../api/predictor/views.py#L94) | Structured logging with redaction |
| SEC-08 | P1 | 7-day non-revocable JWT, no refresh or rotation | [web/lib/auth.ts](../../web/lib/auth.ts) | [ADR-0002](adr/0002-authn-authz.md) |
| SEC-09 | P2 | `/debug-env` page exposed in production | `web/app/debug-env/page.tsx` | Delete or restrict to development |
| SEC-10 | P2 | Pickle model loading: unsafe if artifacts are ever user-supplied or fetched remotely | [api/utils/models.py](../../api/utils/models.py) | Checksums for artifacts; safer formats where possible |

## Correctness bugs

| ID | Pri | Finding | Evidence |
|---|---|---|---|
| BUG-01 | P0 ✅ fixed | Crop-yield model path uses `crop_yield/models` but the files are in `CropYield/models`. It works on case-insensitive Windows and **fails on Linux** (Docker, Render) | [api/crop_yield/views.py:64](../../api/crop_yield/views.py#L64) |
| BUG-02 | P1 | Django `/soil/` form posts to `/api/soil/`, which does not exist (the route is `/api/soil-fertility/`) | [api/soil_fertility/views.py:14](../../api/soil_fertility/views.py#L14) |
| BUG-03 | P1 | Soil scaler is refit from a CSV at runtime using a CWD-relative path; it breaks when the working directory differs and can drift from training | [api/soil_fertility/views.py:50](../../api/soil_fertility/views.py#L50) |
| BUG-04 | P2 | Crop recommendation accepts temperature, humidity and rainfall but ignores them, so the result implies more context than it uses | [api/crop_rf/views.py](../../api/crop_rf/views.py) |
| BUG-05 | P2 | Pest JSON is extracted with a non-greedy regex that stops at the first `}`, so nested JSON fails | [api/predictor/views.py](../../api/predictor/views.py) |
| BUG-06 | P2 | `ModelService` returns `None` on load failure and callers then call `.predict` on `None` | [api/utils/models.py](../../api/utils/models.py) |

## Technical debt

| ID | Pri | Item |
|---|---|---|
| TD-01 | P0 | `npm postinstall` runs migrations **and seed** against `DATABASE_URL` ([web/package.json](../../web/package.json)) |
| TD-02 | P1 | No CI and no meaningful tests in any of the three codebases |
| TD-03 | P1 | Gemini integration duplicated in Next.js and Django with different prompts |
| TD-04 | P1 | Unused heavy dependencies: Flask, FastAPI, uvicorn, torch + transformers (GPT-2 only), `@xenova/transformers` (3B model in a web process), LangChain |
| TD-05 | P2 | Three UI kits (shadcn/Radix, NextUI, MUI) plus two icon sets and two date libraries |
| TD-06 | P2 | 17 model and dataset binaries committed to git |
| TD-07 | P2 | Android app is a WebView pointing at an emulator loopback URL |
| TD-08 | P2 | Epoch `bigint` timestamps; status ints instead of enums |
| TD-09 | P2 | `docs/api.md` claims JWT auth on Django, which does not exist |
