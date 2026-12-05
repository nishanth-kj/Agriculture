# Internal AI/ML service (ADR-0004). Model artifacts are committed under */static/, so the
# image needs no download step. GPT-2/torch/transformers were removed in P5 (#41).
FROM python:3.12-slim-trixie

RUN pip install --no-cache-dir uv

ENV USE_GPU=false \
    UV_HTTP_TIMEOUT=1200 \
    UV_LINK_MODE=copy \
    UV_COMPILE_BYTECODE=1 \
    UV_PROJECT_ENVIRONMENT=/venv \
    PATH="/venv/bin:$PATH" \
    PYTHONUNBUFFERED=1

WORKDIR /app

COPY pyproject.toml uv.lock ./
RUN uv sync --frozen --no-install-project

COPY . .
RUN python manage.py collectstatic --noinput

# Run as an unprivileged user.
RUN useradd --uid 1001 --create-home agri && chown -R agri /app
USER agri

EXPOSE 8000

# Keep TensorFlow small enough for 512 MB-1 GB instances.
ENV TF_CPP_MIN_LOG_LEVEL=3 \
    TF_ENABLE_ONEDNN_OPTS=0 \
    MALLOC_TRIM_THRESHOLD_=100000 \
    TF_NUM_INTEROP_THREADS=1 \
    TF_NUM_INTRAOP_THREADS=1 \
    OMP_NUM_THREADS=1 \
    MKL_NUM_THREADS=1

HEALTHCHECK --interval=30s --timeout=5s --start-period=60s --retries=3 \
  CMD python -c "import urllib.request,os; urllib.request.urlopen(f'http://127.0.0.1:{os.getenv(\"PORT\",\"8000\")}/internal/v1/health/', timeout=4)"

# One worker with threads stays under small-instance memory limits; --preload loads once.
CMD ["sh", "-c", "gunicorn agri_backend.wsgi:application --bind 0.0.0.0:${PORT:-8000} --workers 1 --threads 4 --timeout 300 --preload"]
