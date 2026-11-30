import hmac

from django.conf import settings
from rest_framework.exceptions import AuthenticationFailed, PermissionDenied
from rest_framework.permissions import BasePermission

HEADER = "HTTP_X_SERVICE_TOKEN"


class ServiceTokenPermission(BasePermission):
    """Allows the request only with the shared service token.

    Fails closed: if AI_SERVICE_TOKEN is not configured, every internal request is
    refused, so a misconfigured deployment cannot expose inference publicly.
    """

    def has_permission(self, request, view):
        expected = getattr(settings, "AI_SERVICE_TOKEN", "") or ""
        if not expected:
            raise PermissionDenied("internal API disabled: AI_SERVICE_TOKEN is not configured")
        given = request.META.get(HEADER, "")
        if not given:
            raise AuthenticationFailed("missing X-Service-Token")
        if not hmac.compare_digest(given.encode(), expected.encode()):
            raise AuthenticationFailed("invalid X-Service-Token")
        return True
