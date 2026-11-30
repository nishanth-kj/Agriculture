"""Inference functions. Pure input -> output; no HTTP, no database.

Heavy libraries (numpy, tensorflow, google-genai) are imported lazily so the service and
its tests start fast. Errors are raised as:
  * ModelUnavailable -> HTTP 503 (Rust retries)
  * InvalidModelOutput -> HTTP 502 (Rust retries)
"""

import json
import os
import re

from internal import prompts
from internal.models_registry import MODELS
from internal.serializers import SoilParametersSerializer


class ModelUnavailable(Exception):
    pass


class InvalidModelOutput(Exception):
    pass


# ---------- Classical models ----------

_soil_scaler = None


def _soil_scaler_fitted():
    global _soil_scaler
    if _soil_scaler is None:
        try:
            from pandas import read_csv
            from sklearn.preprocessing import StandardScaler
        except ImportError as e:  # pragma: no cover - depends on deployment image
            raise ModelUnavailable(f"ML libraries missing: {e}") from e
        base = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
        csv = os.path.join(base, "soil_fertility", "static", "DataSets", "Soil Fertility Data (Modified Data).csv")
        if not os.path.exists(csv):
            raise ModelUnavailable("soil training data missing")
        from utils.models import ArtifactIntegrityError, verify_artifact

        try:
            verify_artifact(csv)
        except ArtifactIntegrityError as e:
            raise ModelUnavailable(str(e)) from e
        df = read_csv(csv)
        scaler = StandardScaler()
        scaler.fit(df.drop(columns=["fertility"]))
        _soil_scaler = scaler
    return _soil_scaler


def _load(task, key, path, loader):
    from utils.models import ModelService

    if not path or not os.path.exists(path):
        raise ModelUnavailable(f"model artifact for {task} not found")
    model = ModelService.get_model(key, path, loader_type=loader)
    if model is None:
        raise ModelUnavailable(f"model for {task} failed to load")
    return model


def soil_fertility(params):
    import numpy as np

    meta = MODELS["soil-fertility"]
    model = _load("soil-fertility", "soil_model", meta["artifact"], "keras")
    row = np.array([[params[k] for k in SoilParametersSerializer.ORDER]])
    scaled = _soil_scaler_fitted().transform(row)
    probs = model.predict(scaled, verbose=0)
    idx = int(np.argmax(probs, axis=1)[0])
    classes = meta["classes"]
    return {
        "fertility_class": classes[idx] if idx < len(classes) else "Unknown",
        "confidence": float(np.max(probs)),
    }


CROP_LABELS = {
    1: "Rice", 2: "Maize", 3: "Jute", 4: "Cotton", 5: "Coconut", 6: "Papaya", 7: "Orange",
    8: "Apple", 9: "Muskmelon", 10: "Watermelon", 11: "Grapes", 12: "Mango", 13: "Banana",
    14: "Pomegranate", 15: "Lentil", 16: "Blackgram", 17: "Mungbean", 18: "Mothbeans",
    19: "Pigeonpeas", 20: "Kidneybeans", 21: "Chickpea", 22: "Coffee",
}
FERTILIZER_LABELS = {
    0: "Urea", 1: "DAP", 2: "Fourteen-Thirty Five-Fourteen", 3: "Twenty Eight-Twenty Eight",
    4: "Seventeen-Seventeen-Seventeen", 5: "Twenty-Twenty", 6: "Ten-Twenty Six-Twenty Six",
}


def crop_recommendation(params):
    import numpy as np

    base = os.path.dirname(MODELS["crop-recommendation"]["artifact"])
    nb = _load("crop-recommendation", "nb_model", os.path.join(base, "naive_bayes_model.pkl"), "pickle")
    rf = _load("crop-recommendation", "rf_model", os.path.join(base, "random_forest_model.pkl"), "pickle")
    features = np.array([[params["N"], params["P"], params["K"], params["ph"]]])
    crop = int(nb.predict(features)[0])
    fert = int(rf.predict(features)[0])
    return {
        "predicted_crop": CROP_LABELS.get(crop, "Unknown Crop"),
        "recommended_fertilizer": FERTILIZER_LABELS.get(fert, "Unknown Fertilizer"),
    }


# ---------- LLM tasks ----------


def llm(prompt):
    """Single entry point to the LLM provider (Gemini), so tests can patch one function."""
    if not os.getenv("GEMINI_API_KEY"):
        raise ModelUnavailable("GEMINI_API_KEY is not configured")
    try:
        from predictor.run import run
    except ImportError as e:  # pragma: no cover
        raise ModelUnavailable(f"LLM client missing: {e}") from e
    try:
        text = run(prompt)
    except Exception as e:  # provider/network errors are transient from our point of view
        raise ModelUnavailable(f"LLM call failed: {type(e).__name__}") from e
    if not text or not str(text).strip():
        raise InvalidModelOutput("LLM returned an empty response")
    return str(text)


def crop_yield(data):
    return {"response": llm(prompts.crop_yield(data)).strip()}


def _first_json_object(text):
    match = re.search(r"\{[\s\S]*\}", text)
    if not match:
        raise InvalidModelOutput("LLM response contained no JSON object")
    try:
        return json.loads(match.group(0))
    except json.JSONDecodeError as e:
        raise InvalidModelOutput("LLM response JSON could not be parsed") from e


def _str_list(value, limit=10):
    if not isinstance(value, list):
        return []
    return [str(v)[:300] for v in value[:limit]]


def pest_diagnosis(data):
    parsed = _first_json_object(llm(prompts.pest_diagnosis(data)))
    if not parsed.get("prediction"):
        raise InvalidModelOutput("LLM response missing `prediction`")
    level = str(parsed.get("confidenceLevel") or parsed.get("confidence_level") or "Low")
    return {
        "prediction": str(parsed["prediction"])[:200],
        "confidence_level": level if level in ("High", "Medium", "Low") else "Low",
        "prevention_methods": _str_list(parsed.get("preventionMethods") or parsed.get("prevention_methods")),
        "treatment_options": _str_list(parsed.get("treatmentOptions") or parsed.get("treatment_options")),
    }


def assistant_chat(data):
    return {"reply": llm(prompts.assistant_chat(data)).strip()}
