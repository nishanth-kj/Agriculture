"""Model metadata (#41): what each inference task runs, where its artifact lives, what it
needs as input and its known limitations. Returned by GET /internal/v1/models/ and echoed
in every inference response so stored results record which model produced them."""

import os

BASE_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

LLM_MODEL = os.getenv("GEMINI_MODEL", "gemini-2.0-flash")

MODELS = {
    "soil-fertility": {
        "name": "soil_fertility_dl",
        "version": "1.0.0",
        "kind": "keras",
        "artifact": os.path.join(BASE_DIR, "soil_fertility", "static", "Models", "soil_fertility_dl_model.h5"),
        "inputs": ["N", "P", "K", "pH", "EC", "OC", "S", "Zn", "Fe", "Cu", "Mn", "B"],
        "outputs": ["fertility_class", "confidence"],
        "classes": ["Less Fertile", "Fertile", "Highly Fertile"],
        "limitations": [
            "Scaler is fitted at load time from the bundled training CSV.",
            "Trained on a single regional dataset; confidence is the softmax maximum, not calibrated.",
        ],
    },
    "crop-recommendation": {
        "name": "crop_rf_naive_bayes",
        "version": "1.0.0",
        "kind": "pickle",
        "artifact": os.path.join(BASE_DIR, "crop_rf", "static", "models", "naive_bayes_model.pkl"),
        "inputs": ["N", "P", "K", "ph"],
        "outputs": ["predicted_crop", "recommended_fertilizer"],
        "limitations": [
            "Uses only N, P, K and pH; ignores rainfall, temperature and humidity.",
            "Fertilizer comes from a separate random-forest model on the same four features.",
        ],
    },
    "crop-yield": {
        "name": "gemini",
        "version": LLM_MODEL,
        "kind": "llm",
        "artifact": None,
        "inputs": ["crop", "season", "state", "area_hectares", "custom_question?", "soil_health?"],
        "outputs": ["response"],
        "limitations": ["LLM-generated estimate; not grounded in local yield data. Verify with an agronomist."],
    },
    "pest-diagnosis": {
        "name": "gemini",
        "version": LLM_MODEL,
        "kind": "llm",
        "artifact": None,
        "inputs": ["message", "crop_type", "location", "observed_symptoms?", "growth_stage?", "weather?"],
        "outputs": ["prediction", "confidence_level", "prevention_methods", "treatment_options"],
        "limitations": ["Text-only diagnosis without images; confidence is the model's self-assessment."],
    },
    "assistant-chat": {
        "name": "gemini",
        "version": LLM_MODEL,
        "kind": "llm",
        "artifact": None,
        "inputs": ["message", "history?"],
        "outputs": ["reply"],
        "limitations": ["General agricultural guidance; not a substitute for local extension services."],
    },
}


def model_ref(task):
    m = MODELS[task]
    return {"name": m["name"], "version": m["version"]}


def public_metadata():
    out = []
    for task, m in MODELS.items():
        artifact = m["artifact"]
        out.append(
            {
                "task": task,
                "name": m["name"],
                "version": m["version"],
                "kind": m["kind"],
                "inputs": m["inputs"],
                "outputs": m["outputs"],
                "limitations": m["limitations"],
                "artifact_present": None if artifact is None else os.path.exists(artifact),
            }
        )
    return out
