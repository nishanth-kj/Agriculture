"""Model loading with integrity checks (SEC-10, BUG-06).

Every artifact must be listed in model_checksums.json with its SHA-256. A file that is
missing from the manifest or whose hash differs is refused *before* it is unpickled or
deserialized, so a swapped or tampered artifact can never execute code. Regenerate the
manifest only when a model is deliberately retrained (see docs/ai-models.md).
"""

import hashlib
import json
import logging
import os
import threading

log = logging.getLogger("models")

BASE_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MANIFEST_PATH = os.path.join(BASE_DIR, "model_checksums.json")

# Check environment for GPU usage
if os.getenv("USE_GPU", "false").lower() != "true":
    os.environ["CUDA_VISIBLE_DEVICES"] = "-1"


class ArtifactIntegrityError(Exception):
    pass


def _manifest():
    with open(MANIFEST_PATH, encoding="utf-8") as f:
        return json.load(f)["artifacts"]


def sha256_of(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def verify_artifact(path):
    """Raises ArtifactIntegrityError unless `path` matches its manifest checksum."""
    rel = os.path.relpath(os.path.abspath(path), BASE_DIR).replace(os.sep, "/")
    expected = _manifest().get(rel)
    if expected is None:
        raise ArtifactIntegrityError(f"{rel} is not listed in model_checksums.json")
    actual = sha256_of(path)
    if actual != expected:
        raise ArtifactIntegrityError(f"{rel} checksum mismatch")
    return rel


class ModelService:
    _models = {}
    _lock = threading.Lock()

    @classmethod
    def get_model(cls, key, path, loader_type="pickle"):
        """Loads (once) and returns a model, or None if it is missing, tampered or broken.

        Callers must handle None; use `require_model` to get an exception instead.
        """
        with cls._lock:
            if key in cls._models:
                return cls._models[key]
            try:
                rel = verify_artifact(path)
                log.info("loading model key=%s path=%s", key, rel)
                if loader_type == "pickle":
                    import pickle

                    with open(path, "rb") as f:
                        model = pickle.load(f)
                elif loader_type == "keras":
                    import tensorflow as tf

                    model = tf.keras.models.load_model(path, compile=False)
                else:
                    raise ValueError(f"unknown loader {loader_type}")
            except Exception as e:  # missing file, integrity failure, deserialization error
                log.error("failed to load model key=%s error=%s", key, e)
                return None
            cls._models[key] = model
            return model

    @classmethod
    def require_model(cls, key, path, loader_type="pickle"):
        model = cls.get_model(key, path, loader_type)
        if model is None:
            raise RuntimeError(f"model `{key}` is unavailable")
        return model
