"""URLs: only the internal inference API (/internal/v1/*)."""

from django.urls import include, path

urlpatterns = [
    path("", include("internal.urls")),
]
