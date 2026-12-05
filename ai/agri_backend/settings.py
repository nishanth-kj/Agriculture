"""Settings for the internal AI service.

Stateless inference called only by the Rust API (`/internal/v1/*`, service token). It has no
database, no sessions or admin, no templates or static files, and no CORS: browsers never
call it.
"""

import os
import sys
from pathlib import Path

from dotenv import load_dotenv

BASE_DIR = Path(__file__).resolve().parent.parent
load_dotenv(BASE_DIR / ".env")

DEBUG = os.getenv("DEBUG", "false").lower() == "true"

SECRET_KEY = os.getenv("SECRET_KEY", "")
if not SECRET_KEY:
    if DEBUG or (len(sys.argv) > 1 and sys.argv[1] in {"test", "check"}):
        SECRET_KEY = "dev-only-insecure-secret-key"
    else:
        from django.core.exceptions import ImproperlyConfigured

        raise ImproperlyConfigured("SECRET_KEY must be set when DEBUG is false")

# Shared secret required on every /internal/v1/* request (fail closed when empty).
AI_SERVICE_TOKEN = os.getenv("AI_SERVICE_TOKEN", "")

ALLOWED_HOSTS = [
    h.strip() for h in os.getenv("ALLOWED_HOSTS", "localhost,127.0.0.1,ai").split(",") if h.strip()
]

INSTALLED_APPS = [
    "rest_framework",
    "internal",
]

MIDDLEWARE = [
    "django.middleware.security.SecurityMiddleware",
    "django.middleware.common.CommonMiddleware",
]

ROOT_URLCONF = "agri_backend.urls"
WSGI_APPLICATION = "agri_backend.wsgi.application"

DATABASES = {}

REST_FRAMEWORK = {
    "DEFAULT_AUTHENTICATION_CLASSES": [],
    "DEFAULT_PERMISSION_CLASSES": [],
    "DEFAULT_RENDERER_CLASSES": ["rest_framework.renderers.JSONRenderer"],
    "DEFAULT_PARSER_CLASSES": ["rest_framework.parsers.JSONParser"],
    "UNAUTHENTICATED_USER": None,
}

LANGUAGE_CODE = "en-us"
TIME_ZONE = "UTC"
USE_I18N = False
USE_TZ = True
