# syntax=docker/dockerfile:1.7
# Internal AI/ML service (ADR-0004). Model artifacts are committed under */static/, so the
# image needs no download step. Build: uv installs the locked dependencies into /venv with a
# cache mount. Runtime: slim Python with only /venv and the app (no uv, pip cache or tools).

# ---- dependencies -----------------------------------------------------------
FROM python:3.12-slim-trixie AS builder
COPY --from=ghcr.io/astral-sh/uv:latest /uv /usr/local/bin/uv
ENV UV_LINK_MODE=copy \
    UV_COMPILE_BYTECODE=1 \
    UV_PYTHON_DOWNLOADS=never \
    UV_PROJECT_ENVIRONMENT=/venv
WORKDIR /app
COPY pyproject.toml uv.lock ./
RUN --mount=type=cache,target=/root/.cache/uv \
    uv sync --frozen --no-dev --no-install-project

# ---- runtime ----------------------------------------------------------------
FROM python:3.12-slim-trixie AS runner
# TF_*/OMP/MKL settings keep TensorFlow small enough for 512 MB-1 GB instances.
ENV PATH="/venv/bin:$PATH" \
    PYTHONUNBUFFERED=1 \
    PYTHONDONTWRITEBYTECODE=1 \
    USE_GPU=false \
    TF_CPP_MIN_LOG_LEVEL=3 \
    TF_ENABLE_ONEDNN_OPTS=0 \
    TF_NUM_INTEROP_THREADS=1 \
    TF_NUM_INTRAOP_THREADS=1 \
    OMP_NUM_THREADS=1 \
    MKL_NUM_THREADS=1 \
    MALLOC_TRIM_THRESHOLD_=100000

RUN useradd --uid 1001 --user-group --no-create-home --shell /usr/sbin/nologin agri
WORKDIR /app
COPY --from=builder /venv /venv
COPY --chown=agri:agri . .
RUN python manage.py collectstatic --noinput

USER agri
EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=60s --retries=3 \
    CMD python -c "import urllib.request,os; urllib.request.urlopen(f'http://127.0.0.1:{os.getenv(\"PORT\",\"8000\")}/internal/v1/health/', timeout=4)"

# One worker with threads stays under small-instance memory limits; --preload loads once.
CMD ["sh", "-c", "gunicorn agri_backend.wsgi:application --bind 0.0.0.0:${PORT:-8000} --workers 1 --threads 4 --timeout 300 --preload"]
