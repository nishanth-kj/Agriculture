import logging
import time

from rest_framework.response import Response
from rest_framework.views import APIView

from internal import inference, serializers
from internal.auth import ServiceTokenPermission
from internal.models_registry import model_ref, public_metadata

log = logging.getLogger("internal")


class InternalView(APIView):
    """Base for internal endpoints: token auth, no sessions/CSRF, JSON only."""

    authentication_classes = []
    permission_classes = [ServiceTokenPermission]


class InferView(InternalView):
    task = None
    serializer_class = None
    fn = None

    def post(self, request):
        s = self.serializer_class(data=request.data)
        if not s.is_valid():
            return Response({"detail": "validation failed", "errors": s.errors}, status=400)
        started = time.monotonic()
        try:
            result = type(self).fn(s.validated_data)
        except inference.ModelUnavailable as e:
            log.warning("inference unavailable task=%s error=%s", self.task, e)
            return Response({"detail": str(e)}, status=503)
        except inference.InvalidModelOutput as e:
            log.warning("invalid model output task=%s error=%s", self.task, e)
            return Response({"detail": str(e)}, status=502)
        log.info("inference ok task=%s ms=%d", self.task, (time.monotonic() - started) * 1000)
        return Response({"result": result, "model": model_ref(self.task)})


class SoilFertilityView(InferView):
    task = "soil-fertility"
    serializer_class = serializers.SoilParametersSerializer
    fn = staticmethod(lambda d: inference.soil_fertility(d))


class CropRecommendationView(InferView):
    task = "crop-recommendation"
    serializer_class = serializers.CropRecommendationSerializer
    fn = staticmethod(lambda d: inference.crop_recommendation(d))


class CropYieldView(InferView):
    task = "crop-yield"
    serializer_class = serializers.CropYieldSerializer
    fn = staticmethod(lambda d: inference.crop_yield(d))


class PestDiagnosisView(InferView):
    task = "pest-diagnosis"
    serializer_class = serializers.PestDiagnosisSerializer
    fn = staticmethod(lambda d: inference.pest_diagnosis(d))


class AssistantChatView(InferView):
    task = "assistant-chat"
    serializer_class = serializers.AssistantChatSerializer
    fn = staticmethod(lambda d: inference.assistant_chat(d))


class ModelsView(InternalView):
    def get(self, request):
        return Response({"models": public_metadata()})


class HealthView(APIView):
    """Unauthenticated liveness for orchestrators; reveals nothing."""

    authentication_classes = []
    permission_classes = []

    def get(self, request):
        return Response({"status": "ok"})
