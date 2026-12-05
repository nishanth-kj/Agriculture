# AgriTech

An agriculture platform for smallholder farmers: farm inventory, soil analysis, crop
advice, pest diagnosis and reminders, on the web and Android.

| Component | Path | Stack | Role |
| --- | --- | --- | --- |
| Public API | [`api/`](api) | Rust, Actix Web, Diesel | The only public backend: `/api/v1`, auth, farm roles, jobs, scheduler |
| Worker | [`api/`](api) (`agriculture-api worker`) | Rust | Job queue workers, lease sweeper, scheduler |
| AI service | [`ai/`](ai) | Django | Internal inference (`/internal/v1`, service-token auth) |
| Web | [`web/`](web) | Next.js | UI; proxies to the Rust API when `RUST_API_URL` is set |
| Android | [`mobile/android`](mobile/android) | Java | WebView UI plus a native API client with an offline outbox |
| Database | — | PostgreSQL | Data **and** job queue (no Redis) |

The architecture, decisions and migration plan are in [docs/architecture](docs/architecture).

## Quick start

### PostgreSQL (once)

Use the PostgreSQL installed on your machine (not a container):

```bash
psql -U postgres -c "create database agriculture"
```

### Option 1: Docker Compose

Create a root `.env` file:

```env
DB_PASS=<your postgres password>
JWT_SECRET=<32+ random characters>
AI_SERVICE_TOKEN=<random token>
```

Then:

```bash
docker compose up --build
```

- Web: <http://localhost:3000>
- API: <http://localhost:8080>; Swagger UI at `/api/v1/docs`, readiness at `/health/ready`
- AI service: <http://localhost:8000>; `/internal/v1/*` requires the service token

### Option 2: Run each service

```bash
# Rust API + worker (see api/README.md)
cd api && cp .env.example .env   # set DATABASE_URL, JWT_SECRET, AI_SERVICE_TOKEN
cargo run                         # API on :8080, applies migrations
cargo run -- worker                # job workers + scheduler
cargo run -- seed                  # demo admin + farmer from the SEED_* values in api/.env

# Django AI service
cd ai && cp .env.example .env     # set AI_SERVICE_TOKEN (same value), GEMINI_API_KEY
uv sync && python manage.py runserver

# Web
cd web && cp .env.example .env.local   # set RUST_API_URL=http://localhost:8080
npm install && npm run dev
```

`npm install` no longer touches the database. Migrations are owned by the Rust API.

## Tests

```bash
cd api && cargo test                              # set TEST_DATABASE_URL for the PostgreSQL suites
cd ai  && python manage.py test internal
cd web && npm test
cd mobile/android && ./gradlew testDebugUnitTest
```

## Documentation

| Topic | Document |
| --- | --- |
| API guide (auth, farms, jobs, errors) | [docs/api.md](docs/api.md) |
| Architecture, ADRs, issue status | [docs/architecture](docs/architecture) |
| AI models and limitations | [docs/ai-models.md](docs/ai-models.md) |
| Internal AI contract | [docs/contracts/ai-internal-v1.md](docs/contracts/ai-internal-v1.md) |
| Deploy, incidents, backups, secrets | [docs/runbooks](docs/runbooks) |
| Release process | [docs/release.md](docs/release.md), [CHANGELOG.md](CHANGELOG.md) |
| Roadmap | [docs/roadmap.md](docs/roadmap.md) |
| Farmer guide | [docs/farmer-guide.md](docs/farmer-guide.md) |
| Local setup details | [docs/installation.md](docs/installation.md) |

## Security

- Never commit secrets. Every service reads them from the environment; see each
  `.env.example`.
- Report vulnerabilities privately to the maintainers rather than in public issues.
- The data.gov.in key used to ship to browsers and must be rotated. See
  [docs/runbooks/secrets.md](docs/runbooks/secrets.md).
