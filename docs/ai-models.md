# AI Models

The Django service in [`ai/`](../ai) runs five inference tasks. Model metadata is served
at `GET /internal/v1/models/` from
[ai/internal/models_registry.py](../ai/internal/models_registry.py). This page is the
human-readable version.

| Task | Model | Kind | Artifact | Known limitations |
| --- | --- | --- | --- | --- |
| soil-fertility | `soil_fertility_dl` 1.0.0 | Keras dense network | `artifacts/soil_fertility/model.h5` | Scaler is fitted at load time from the bundled training CSV; single regional dataset; confidence is the softmax maximum and is **not calibrated** |
| crop-recommendation | `crop_rf_naive_bayes` 1.0.0 | Naive Bayes (crop) + random forest (fertilizer) | `artifacts/crop_recommendation/*.pkl` | Uses only N, P, K and pH. Rainfall, temperature and humidity are ignored (BUG-04), so results imply more context than they use |
| crop-yield | Gemini (`GEMINI_MODEL`, default `gemini-2.0-flash`) | LLM | — | Estimate is not grounded in local yield data; label it as advice |
| pest-diagnosis | Gemini | LLM | — | Text-only (no images); confidence is the model's self-assessment |
| assistant-chat | Gemini | LLM | — | General guidance; defers to local experts for dosage and emergencies |

Model files live in `ai/artifacts/` and are checked against `ai/model_checksums.json`
before loading. The service has no public routes: only the Rust API calls `/internal/v1`.

## How results should be presented

- Always show which model produced a result (`result.model`) and its date.
- Show the limitations above next to the result, especially for crop recommendation and
  for every LLM answer.
- Never present an LLM answer as a measured value.

## Artifact integrity (SEC-10)

Every artifact is pinned by SHA-256 in
[ai/model_checksums.json](../ai/model_checksums.json). `ModelService` verifies the hash
**before** unpickling or loading. A missing, unlisted or changed file is refused and the
task returns 503, which the job queue retries. `.gitattributes` marks artifacts and
datasets as binary so checkouts never alter their bytes.

## Updating a model

1. Retrain from [ai/training](../ai/training) and replace the artifact under `*/static/`.
2. Bump `version` in `models_registry.py`. Add any new limitations.
3. Regenerate the checksum entry:
   `sha256sum <artifact>`, then update `model_checksums.json` (repository-relative path).
4. Run `python manage.py test internal`. The manifest test checks every listed artifact.
5. Record before/after metrics on a held-out set in the pull request. A model that is
   worse on the held-out set is not merged.

## Prompts

LLM prompts live in [ai/internal/prompts.py](../ai/internal/prompts.py) (`PROMPT_VERSION`).

- User text is placed in delimited blocks and labelled as data, which reduces prompt
  injection.
- The service never logs prompts or responses (SEC-07).
- A prompt change bumps `PROMPT_VERSION`.
