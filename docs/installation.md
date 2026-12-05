# Installation and Setup Guide

This guide covers the installation process for the AgriTech platform. You can choose between a Docker-based setup (recommended) or a manual setup.

## Prerequisites

- **Git**: For cloning the repository.
- **Docker and Docker Compose** (for Docker setup).
- **Python 3.12+** (for manual backend setup).
- **Node.js 26 LTS+** and **npm** (for manual frontend setup).

---

## Docker Setup (Recommended)

The easiest way to get AgriTech running is using Docker. This handles the backend and frontend containers automatically.

1.  **Clone the Repository**
    ```bash
    git clone https://github.com/nishanth-kj/agriculture.git
    cd agriculture
    ```

2.  **Configure Environment & Start Services**
    ```bash
    cp .env.example .env
    docker compose up --build
    ```
    If PostgreSQL is not installed on your host machine, include the optional database container profile:
    ```bash
    DB_HOST=postgres docker compose --profile db up --build
    ```

3.  **Access the Application**
    - Frontend Dashboard: http://localhost:3000 (readiness: `http://localhost:3000/api/health?ready=1`)
    - Rust Public API: http://localhost:4000 (readiness: `http://localhost:4000/health/ready`)
    - Django AI Service: http://localhost:8000/api/ (internal health: `http://localhost:8000/internal/v1/health/`)
    - API Documentation: http://localhost:8000/docs/

4.  **Stop Services**
    Press `Ctrl+C` or run:
    ```bash
    docker compose down
    ```

---

## Manual Setup

If you prefer to run services individually or for development purposes without Docker.

### 1. Backend Setup (Django API)

The backend uses `uv` for fast package management, but standard `pip` works as well.

1.  **Navigate to the API Directory**
    ```bash
    cd ai
    ```

2.  **Create Virtual Environment and Install Dependencies**

    Using `uv` (recommended):
    ```bash
    pip install uv
    uv sync
    ```

    Using standard `pip`:
    ```bash
    python -m venv venv
    # Windows
    venv\Scripts\activate
    # Linux/Mac
    source venv/bin/activate

    pip install -r requirements.txt
    ```

3.  **Run Migrations**
    ```bash
    python manage.py migrate
    ```

4.  **Start the Server**
    ```bash
    python manage.py runserver
    ```
    The backend will be available at `http://localhost:8000`.

### 2. Frontend Setup (Next.js)

1.  **Navigate to the Web Directory**
    ```bash
    cd web
    ```

2.  **Install Dependencies**
    ```bash
    npm install
    ```

3.  **Environment Configuration**
    Create a `.env` file in the `web` directory from the template:
    ```bash
    cp .env.example .env
    ```

    Key variables:
    ```env
    DATABASE_URL=""                     # Prisma database connection string
    API_URL=http://localhost:8000       # Backend API base URL
    JWT_SECRET=your_jwt_secret          # Secret for JWT token signing
    ```

4.  **Start Development Server**
    ```bash
    npm run dev
    ```
    The frontend will be available at `http://localhost:3000`.

---

## Environment Variables

### Backend (`ai/.env`)

Create an `.env` file from the template:
```bash
cp .env.example .env
```

| Variable | Required | Description |
| --- | --- | --- |
| `GEMINI_API_KEY` | Yes | Google Gemini API key for the LLM tasks |
| `AI_SERVICE_TOKEN` | Yes | Shared secret for `/internal/v1/*`; must equal the value in `api/.env` |
| `SECRET_KEY` | Yes in production | Django refuses to start without it unless `DEBUG=true` |
| `DEBUG` | Optional | `true` only for local development |

### Rust API (`api/.env`)

See [api/.env.example](../api/.env.example). The required values are `DATABASE_URL`,
`JWT_SECRET` (16+ characters, the same as web) and `AI_SERVICE_TOKEN`.

### Frontend (`web/.env`)

Create an `.env` file from the template:
```bash
cp .env.example .env
```

| Variable | Required | Description |
| --- | --- | --- |
| `DATABASE_URL` | Yes (until P10) | PostgreSQL connection string for the legacy route handlers |
| `API_URL` | Yes (until P10) | Django base URL for the legacy routes (e.g. `http://localhost:8000`) |
| `JWT_SECRET` | Yes | Same value as the Rust API, so both accept each other's tokens |
| `RUST_API_URL` | Recommended | `http://localhost:4000`; when set, auth, inventory, soil, dashboard, pest and chat go through the Rust API |
| `DATA_GOV_API_KEY` | Optional | data.gov.in key for market prices (server-side only) |

---

## Troubleshooting

-   **Port Conflicts**: Ensure ports `3000` (frontend) and `8000` (backend) are free.
-   **Database Issues**: The platform uses PostgreSQL only. Check `DATABASE_URL` and that `/health/ready` on the API returns 200.
-   **Missing Models**: If you see errors about missing `.pkl` files, ensure the model files are present in `ai/crop_rf/static/models/`.
-   **Gemini API**: If AI prediction features fail, verify your `GEMINI_API_KEY` is set correctly in `ai/.env`.
