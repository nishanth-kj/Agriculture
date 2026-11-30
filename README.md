# AgriTech

AgriTech is an agriculture platform with:
- A Rust (Actix Web) API in `api/` and a Django AI/ML service in `ai/`
- A Next.js app in `web/`

## Repository Structure

- `api/`: Rust Actix Web public API (in progress, see docs/architecture)
- `ai/`: Django AI/ML inference service
- `web/`: frontend app and API routes
- `docs/`: setup and API documentation
- `mobile/`: mobile client resources

## Quick Start

### Option 1: Docker

```bash
docker compose up --build   # needs PostgreSQL running on the host (see below)
```

- Web: `http://localhost:3000`
- Rust API: `http://localhost:4000` (docs at `/api/v1/docs`, health at `/health/ready`)
- Django AI service: `http://localhost:8000`
- PostgreSQL: **not in Docker** — uses the PostgreSQL server installed on your machine (`localhost:5432`, database `agriculture`). Create it once with `psql -U postgres -c "create database agriculture"`. No Redis; PostgreSQL is also the job queue.

### Option 2: Manual

Rust API (needs PostgreSQL; see [api/README.md](api/README.md)):

```bash
cd api
cp .env.example .env
cargo run
```

Django AI service:

```bash
cd ai
uv sync
python manage.py migrate
python manage.py runserver
```

Frontend:

```bash
cd web
npm install
npm run dev
```

## Environment Variables

### `web/.env.local`

```env
DATABASE_URL=
API_URL=http://localhost:8000
JWT_SECRET=replace_with_a_strong_secret
GEMINI_API_KEY=replace_with_gemini_key
NEXT_PUBLIC_DATA_GOV_API_KEY=replace_with_data_gov_api_key
```

### `ai/.env`

```env
GEMINI_API_KEY=replace_with_gemini_key
SECRET_KEY=replace_with_django_secret
DEBUG=True
```

## Security Notes

- Do not commit real API keys, secrets, or tokens.
- Rotate any key that was previously committed.
- Use `.env` and `.env.local` for local configuration.

## Documentation

- Setup: `docs/installation.md`
- API: `docs/api.md`
- Overview: `docs/guide.md`
