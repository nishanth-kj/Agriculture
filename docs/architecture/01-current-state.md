# Current-State Inventory (Baseline)

> Status: baseline as of 2026-11-30, branch `epic/34-platform-modernization`, commit `d9a8172`.
> Part of [#35](https://github.com/nishanth-kj/Agriculture/issues/35) / epic [#34](https://github.com/nishanth-kj/Agriculture/issues/34).
> Every claim links to the source file it was taken from. Paths are relative to the repo root.

## 1. System overview (as built today)

```mermaid
flowchart LR
    subgraph Clients
        BR["Browser"]
        AND["Android WebView shell\nloads http://10.0.2.2:3000"]
    end

    subgraph Web["Next.js 15 (web/)"]
        PAGES["Pages / dashboards"]
        ROUTES["Route handlers app/api/**\nJWT cookie auth, RBAC checks"]
        DRZ["Drizzle ORM"]
        GEM1["Gemini SDK\n(chat, pest prediction)"]
        XEN["@xenova/transformers\n(local LLM, lib/llm-engine.ts)"]
    end

    subgraph Django["Django 5 + DRF (ai/)"]
        ML["crop_rf / crop_yield / soil_fertility\nsklearn + Keras models"]
        PRED["predictor\nGemini 2.0 Flash / GPT-2"]
        SQLITE[("SQLite\n(unused by domain)")]
    end

    PG[("PostgreSQL\n(owned by Next.js / Drizzle)")]
    DG["data.gov.in\n(market prices, called from browser)"]

    BR --> PAGES
    AND --> PAGES
    PAGES --> ROUTES
    PAGES -->|"direct, NEXT_PUBLIC_API_URL"| Django
    PAGES --> DG
    ROUTES --> DRZ --> PG
    ROUTES --> GEM1
    ROUTES --> XEN
    ROUTES -->|"API_URL"| Django
    Django --> SQLITE
```

Key observation: **there are two backends today**. Next.js route handlers own users, auth, roles,
inventory, soil records and workers in PostgreSQL. Django is a stateless ML/AI inference service
with no authentication. AI calls to Gemini exist in **both** codebases.

## 2. Backend — Django (`ai/`)

Stack: Python ≥3.12, Django ≥5.1, DRF, gunicorn (1 worker, 4 threads) — [api/pyproject.toml](../../ai/pyproject.toml), [api/Dockerfile](../../ai/Dockerfile).

### 2.1 Routes

| Method | Path | Handler | Auth | Notes |
|---|---|---|---|---|
| GET | `/` | `agri_backend.views.home` | none | HTML landing template |
| GET | `/api/` | `agri_backend.views.api_home` | none | welcome JSON |
| GET | `/docs/` | `agri_backend.views.docs` | none | HTML docs |
| GET | `/api/core/` | `AgriAPIHome` | none | welcome JSON (ApiResponse envelope) |
| GET/POST | `/crop-rf/` | `crop_rf.views.index` | none | HTML form |
| POST | `/api/crop-rf/` | `CropFertilizerPredictAPI` | none | Naive Bayes crop + RF fertilizer |
| GET | `/crop-yield/` | `crop_yield.views.index` | none | HTML form, reads CSV per request |
| POST | `/api/crop-yield/` | `CropYieldAPIView` | none | Keras sequence model |
| GET/POST | `/soil/` | `predict_soil_view` | none | HTML form, **broken** (posts to non-existent `/api/soil/`) |
| POST | `/api/soil-fertility/` | `SoilFertilityPredictAPI` | none | Keras classifier |
| POST | `/predictor/` | `predictor.views.predict_crop` | none | GPT-2 local generation (legacy) |
| POST | `/api/prediction/` | `CropPredictionAPIView` | none | Gemini yield/profit text |
| POST | `/api/prediction/pest-predict/` | `PestPredictionAPIView` | none | Gemini pest JSON |
| * | `/api-auth/` | DRF browsable login | session | unused |

Sources: [api/agri_backend/urls.py](../../ai/agri_backend/urls.py), [api/crop_rf/urls.py](../../ai/crop_rf/urls.py), [api/crop_yield/urls.py](../../ai/crop_yield/urls.py), [api/soil_fertility/urls.py](../../ai/soil_fertility/urls.py), [api/predictor/urls.py](../../ai/predictor/urls.py).

### 2.2 ML models and artifacts

| Feature | Artifact(s) | Loader | Inputs |
|---|---|---|---|
| Crop recommendation | `crop_rf/static/models/naive_bayes_model.pkl` | pickle | N, P, K, pH (temperature/humidity/rainfall accepted but **ignored**) |
| Fertilizer recommendation | `crop_rf/static/models/random_forest_model.pkl` | pickle | N, P, K, pH |
| Crop yield | `crop_yield/static/CropYield/models/{model.h5,scaler.pkl,encoders.pkl}` | Keras + pickle | crop, season, state, area, rainfall, fertilizer, pesticide |
| Soil fertility | `soil_fertility/static/Models/soil_fertility_dl_model.h5` | Keras; scaler **re-fitted from CSV at runtime** | 12 soil nutrients |
| Yield/profit text | Gemini `gemini-2.0-flash` | `google-genai` | free text prompt |
| Pest prediction | Gemini `gemini-2.0-flash` | `google-genai` | free text prompt, regex-parsed JSON |
| Legacy text gen | GPT-2 (HF download at image build) | transformers/torch | free text |

Models are lazily cached in-process by `ModelService` — [api/utils/models.py](../../ai/utils/models.py). 17 binary/CSV artifacts are committed to git.

### 2.3 Persistence and configuration

- Database: SQLite at `ai/db.sqlite3`; no domain models (all `models.py` empty) — [api/agri_backend/settings.py:93](../../ai/agri_backend/settings.py#L93).
- Env: `SECRET_KEY`, `DEBUG`, `GEMINI_API_KEY`, `USE_GPU` — [api/.env.example](../../ai/.env.example).
- Response envelope `{status, message, data, error}` — [api/utils/response.py](../../ai/utils/response.py).

## 3. Frontend + BFF — Next.js (`web/`)

Stack: Next.js ^15.5, React 18, Tailwind, shadcn/Radix + NextUI + MUI (three UI kits), Drizzle ORM on `pg` — [web/package.json](../../web/package.json).

### 3.1 Pages

`/`, `/about`, `/contact`, `/contribution`, `/docs`, `/login`, `/signup`, `/profile`,
`/dashboard` (role redirect), `/dashboard/farmer`, `/dashboard/worker`, `/dashboard/admin`, `/debug-env`.
Protected by cookie presence in [web/middleware.ts](../../web/middleware.ts) (`/dashboard`, `/profile`, `/stocks`).

### 3.2 Route handlers (Next.js acting as backend)

| Path | Role check | Data | Notes |
|---|---|---|---|
| `POST /api/auth/register` | none | user, user_role | bcrypt(10) |
| `POST /api/auth/login` | none | user | issues 7-day JWT in httpOnly cookie |
| `POST /api/auth/logout` | none | — | clears cookie |
| `POST /api/auth/me`, `GET/POST /api/auth/profile` | authenticated | user | |
| `POST /api/admin/dashboard` | ADMIN | aggregates | |
| `POST /api/admin/workers` | **authenticated only** | user, worker | list/create/delete — see backlog SEC-01 |
| `POST /api/farmer/dashboard` | FARMER | aggregates | |
| `POST /api/farmer/inventory` | authenticated | stock | delete is **not owner-scoped** — SEC-02 |
| `POST/GET /api/farmer/soil` | authenticated | soil_data | proxies Django `/api/soil-fertility/` |
| `POST /api/farmer/prediction` | authenticated | — | Gemini directly |
| `POST /api/chat` | authenticated | — | Gemini directly |
| `POST /api/worker/dashboard` | WORKER | aggregates | |

Convention: all mutations and reads go through `POST` with an action-by-body-shape pattern
(pagination fields ⇒ list, `id`+`status=0` ⇒ delete, otherwise create) — [web/app/api/admin/workers/route.ts](../../web/app/api/admin/workers/route.ts).

### 3.3 PostgreSQL schema (Drizzle)

Tables: `user` (self-referencing `parent_user_id`, bytea avatar), `role`, `user_role`, `worker`,
`stock`, `soil_data`, `crop_prediction`. Soft delete via `status` int; timestamps as epoch `bigint`;
audit columns `created_by/updated_by`. Three migrations in `web/drizzle/migrations/`.
Sources: [web/drizzle/schema/](../../web/drizzle/schema/).

There is **no farm, plot, season, task, expense, or organization** entity. "Farm" is a free-text
column on `worker`.

Migrations and seeding run in `npm postinstall` — [web/package.json](../../web/package.json) — so any `npm install` mutates the configured database.

### 3.4 External integrations

| Integration | Where | Secret handling |
|---|---|---|
| Google Gemini | `web/app/api/chat`, `web/app/api/farmer/prediction`, `ai/predictor/run.py` | server env `GEMINI_API_KEY` (two copies) |
| data.gov.in market prices | browser, [web/app/dashboard/farmer/page.tsx:110](../../web/app/dashboard/farmer/page.tsx#L110) | `NEXT_PUBLIC_DATA_GOV_API_KEY` — **shipped to the browser** |
| Local LLM (Xenova deepseek-3b) | [web/lib/llm-engine.ts](../../web/lib/llm-engine.ts) | n/a — multi-GB model in a web process |
| Google Maps / Leaflet | dashboard components | |
| Render-hosted Django | fallback URL hard-coded in [web/lib/constants/external-api.ts](../../web/lib/constants/external-api.ts) | |

## 4. Mobile (`mobile/android/`)

A single-activity Java WebView shell that loads `http://10.0.2.2:3000` (emulator host loopback) —
`MainActivity.java`. No native features, no API client, no offline support; only template tests.

## 5. Tests, CI, deployment

| Area | State |
|---|---|
| Django tests | `crop_rf/tests.py`, `predictor/tests.py` — empty stubs |
| Web tests | none; `eslint` only |
| Android tests | template `ExampleUnitTest` / `ExampleInstrumentedTest` |
| CI | **none** (`.github/` has issue/PR templates and a `modernize/java-upgrade` note only) |
| Containers | `docker-compose.yml`: `api` + `web`; no Postgres, no Redis, no healthchecks |
| Hosting | Django on Render (memory-tuned gunicorn); web target unspecified |
| Observability | `print()` / `console.error` only; no health endpoints |

## 6. Feature parity map (legacy → target)

| Legacy capability | Current owner | Target owner | Target API (v1) |
|---|---|---|---|
| Register / login / logout / me / profile | Next.js routes | Rust | `/api/v1/auth/*`, `/api/v1/me` |
| Roles FARMER/WORKER/ADMIN | Next.js + `user_role` | Rust RBAC, farm-scoped | `/api/v1/orgs/{id}/members` |
| Worker management | Next.js `/api/admin/workers` | Rust | `/api/v1/farms/{id}/members` |
| Inventory (stock) | Next.js `/api/farmer/inventory` | Rust | `/api/v1/farms/{id}/inventory` |
| Soil records + fertility prediction | Next.js → Django | Rust (records) + Django (inference) | `/api/v1/farms/{id}/soil-tests`, job `soil.fertility` |
| Crop + fertilizer recommendation | Django `/api/crop-rf/` | Rust → Django internal | job `crop.recommend` |
| Crop yield prediction | Django `/api/crop-yield/` | Rust → Django internal | job `crop.yield` |
| Yield/profit narrative (Gemini) | Django `/api/prediction/` + Next.js | Rust → Django internal | job `advisor.yield_narrative` |
| Pest prediction (Gemini) | Django + Next.js `/api/farmer/prediction` | Rust → Django internal | job `pest.diagnose` |
| Chat assistant | Next.js `/api/chat` | Rust → Django internal | `/api/v1/assistant/messages` |
| Market prices | browser → data.gov.in | Rust integration + cache | `/api/v1/market/prices` |
| Dashboards (admin/farmer/worker) | Next.js | Rust aggregates | `/api/v1/dashboards/*` |
| HTML forms in Django (`/crop-rf/`, `/soil/`, …) | Django templates | **Retire** | — |
| GPT-2 `/predictor/`, Xenova local LLM | Django, Next.js | **Retire** (replaced by AI service) | — |
