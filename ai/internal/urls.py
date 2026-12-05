from django.urls import path

from internal import views

urlpatterns = [
    path("internal/v1/health/", views.HealthView.as_view()),
    path("internal/v1/models/", views.ModelsView.as_view()),
    path("internal/v1/infer/soil-fertility/", views.SoilFertilityView.as_view()),
    path("internal/v1/infer/crop-recommendation/", views.CropRecommendationView.as_view()),
    path("internal/v1/infer/crop-yield/", views.CropYieldView.as_view()),
    path("internal/v1/infer/pest-diagnosis/", views.PestDiagnosisView.as_view()),
    path("internal/v1/infer/assistant-chat/", views.AssistantChatView.as_view()),
]
