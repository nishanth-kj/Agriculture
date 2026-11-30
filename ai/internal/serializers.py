"""Request contracts for /internal/v1/infer/*. They mirror the Rust validators in
api/src/services/jobs/job_types.rs; see docs/contracts/ai-internal-v1.md."""

from rest_framework import serializers


def bounded(min_value, max_value):
    return serializers.FloatField(min_value=min_value, max_value=max_value)


class StrictSerializer(serializers.Serializer):
    """Rejects unknown fields so contract drift is caught, not silently ignored."""

    def to_internal_value(self, data):
        if isinstance(data, dict):
            unknown = set(data) - set(self.fields)
            if unknown:
                raise serializers.ValidationError(
                    {field: ["unknown field"] for field in sorted(unknown)}
                )
        return super().to_internal_value(data)


class SoilParametersSerializer(StrictSerializer):
    N = bounded(0, 10_000)
    P = bounded(0, 10_000)
    K = bounded(0, 10_000)
    pH = bounded(0, 14)
    EC = bounded(0, 100)
    OC = bounded(0, 100)
    S = bounded(0, 10_000)
    Zn = bounded(0, 1_000)
    Fe = bounded(0, 1_000)
    Cu = bounded(0, 1_000)
    Mn = bounded(0, 1_000)
    B = bounded(0, 1_000)

    # Order the soil model was trained on.
    ORDER = ["N", "P", "K", "pH", "EC", "OC", "S", "Zn", "Fe", "Cu", "Mn", "B"]


class CropRecommendationSerializer(StrictSerializer):
    N = bounded(0, 10_000)
    P = bounded(0, 10_000)
    K = bounded(0, 10_000)
    ph = bounded(0, 14)


class CropYieldSerializer(StrictSerializer):
    crop = serializers.CharField(max_length=60)
    season = serializers.CharField(max_length=40)
    state = serializers.CharField(max_length=60)
    area_hectares = serializers.FloatField(min_value=0.0001, max_value=1_000_000)
    custom_question = serializers.CharField(max_length=500, required=False, allow_blank=True)
    soil_test_id = serializers.IntegerField(required=False)
    soil_health = SoilParametersSerializer(required=False)


class PestDiagnosisSerializer(StrictSerializer):
    message = serializers.CharField(max_length=2000)
    crop_type = serializers.CharField(max_length=60)
    location = serializers.CharField(max_length=120)
    observed_symptoms = serializers.ListField(
        child=serializers.CharField(max_length=120), max_length=20, required=False, default=list
    )
    growth_stage = serializers.CharField(max_length=60, required=False)
    weather = serializers.CharField(max_length=120, required=False)


class ChatTurnSerializer(StrictSerializer):
    role = serializers.ChoiceField(choices=["user", "assistant"])
    content = serializers.CharField(max_length=4000)


class AssistantChatSerializer(StrictSerializer):
    message = serializers.CharField(max_length=2000)
    history = ChatTurnSerializer(many=True, required=False, default=list)

    def validate_history(self, value):
        if len(value) > 20:
            raise serializers.ValidationError("at most 20 turns")
        return value
