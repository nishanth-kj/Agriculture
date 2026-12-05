<!-- markdownlint-disable MD033 MD041 -->
<div align="center">

<img src="docs/assets/logo.svg" alt="AgriTech Logo" width="112" height="112" />

# AgriTech

<p>Farm management and decision support for smallholder farmers: inventory, soil analysis,<br />
crop and yield advice, pest diagnosis and reminders, on the web and Android.</p>

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/API-Rust%20%2F%20Actix%20Web-orange?logo=rust)](api)
[![PostgreSQL](https://img.shields.io/badge/DB-PostgreSQL-336791?logo=postgresql)](api/migrations)
[![Next.js](https://img.shields.io/badge/Web-Next.js%2016-black?logo=next.js)](web)
[![Django](https://img.shields.io/badge/AI-Django%205.2-092E20?logo=django)](ai)
[![Android](https://img.shields.io/badge/Mobile-Android-3DDC84?logo=android)](android)
[![iOS](https://img.shields.io/badge/Mobile-iOS-000000?logo=apple)](ios)

<br />

[Architecture](#architecture) • [Quick Start](#quick-start) • [Tests](#tests) • [Documentation](#documentation) • [Contributing](CONTRIBUTING.md)

---

</div>
<!-- markdownlint-restore -->

## Architecture

The Rust API is the heart of the platform: it owns the one PostgreSQL database, every
create/read/update/delete, authentication and the job queue. The web and Android apps
only call it; the AI service is internal and only the API calls it.

| Part | Path | Stack | Role |
| :--- | :--- | :--- | :--- |
| API | [`api`](api) | Rust, Actix Web, Diesel | `/api/v1`, auth and farm roles, jobs, scheduler, migrations |
| Worker | [`api`](api) (`agriculture-api worker`) | Rust | Job workers, lease sweeper, scheduler |
| AI service | [`ai`](ai) | Django, scikit-learn, TensorFlow | Internal inference (`/internal/v1`, service token) |
| Web | [`web`](web) | Next.js, React | UI only; `/api/v1/*` is forwarded to the API |
| Android | [`android`](android) | Java | App with a native API client and offline outbox |
| iOS | [`ios`](ios) | — | Not started; will call `/api/v1` like Android |
| Database | — | PostgreSQL | Data **and** job queue (no Redis) |

| Service | Local URL |
| :--- | :--- |
| Web | <http://localhost:3000> |
| API | <http://localhost:8080> (Swagger UI: `/api/v1/docs`, readiness: `/health/ready`) |
| AI service | <http://localhost:8000> (internal) |

Design decisions and plans: [docs/architecture](docs/architecture).

## Quick Start

Create the database once in the PostgreSQL installed on your machine:

```bash
createdb -U postgres agriculture
```

### Run each service

```bash
# API (applies migrations; SEED=true in .env creates the demo admin and farmer)
cd api && cp .env.example .env    # set DATABASE_URL and JWT_SECRET
cargo run                         # http://localhost:8080
cargo run -- worker               # job workers + scheduler (second terminal)

# AI service
cd ai && cp .env.example .env     # same AI_SERVICE_TOKEN as api/.env; GEMINI_API_KEY for LLM tasks
uv sync && uv run python manage.py runserver

# Web
cd web && cp .env.example .env.local
npm install && npm run dev        # http://localhost:3000
```

Demo accounts (local only, from `api/src/config/seed_config.rs`): `admin` / `Admin@12345`
and `farmer` / `Farmer@12345`.

### Docker Compose

```bash
cp .env.example .env              # set the secrets
docker compose up --build
```

## Tests

```bash
cd api && cargo test                      # integration suites need TEST_DATABASE_URL
cd ai  && python manage.py test internal
cd web && npm test
cd android && ./gradlew testDebugUnitTest
```

## Documentation

| Topic | Document |
| :--- | :--- |
| API guide (auth, farms, jobs, errors) | [docs/api.md](docs/api.md) |
| Architecture, ADRs, issue status | [docs/architecture](docs/architecture) |
| AI models and limitations | [docs/ai-models.md](docs/ai-models.md) |
| Internal AI contract | [docs/contracts/ai-internal-v1.md](docs/contracts/ai-internal-v1.md) |
| Deploy, incidents, secrets | [docs/runbooks](docs/runbooks) |
| Release process | [docs/release.md](docs/release.md), [CHANGELOG.md](CHANGELOG.md) |
| Farmer guide | [docs/farmer-guide.md](docs/farmer-guide.md) |
| Local setup | [docs/installation.md](docs/installation.md) |
| Branches and pull requests | [CONTRIBUTING.md](CONTRIBUTING.md) |

## Security

- Secrets live only in environment variables; see each `.env.example`. Never commit them.
- Report vulnerabilities privately to the maintainers, not in public issues.

## License

[MIT](LICENSE)
