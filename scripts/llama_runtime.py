"""Bounded, loopback-only llama.cpp transport for the weighted ADAM reasoner."""
import hashlib
import json
import os
from pathlib import Path
import time
import urllib.request

ENDPOINT = "http://127.0.0.1:8081"


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        raise ValueError("Local llama.cpp redirect refused")


def request(path, payload=None, timeout=5):
    encoded = None if payload is None else json.dumps(payload, separators=(",", ":")).encode()
    req = urllib.request.Request(ENDPOINT + path, data=encoded,
                                 headers={"Content-Type": "application/json"})
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect())
    with opener.open(req, timeout=timeout) as response:
        body = response.read(65537)
    if len(body) > 65536:
        raise ValueError("llama.cpp response exceeds 64 KiB")
    result = json.loads(body)
    if not isinstance(result, dict) or result.get("error"):
        raise ValueError("llama.cpp returned an error or invalid object")
    return result


def identity(model, timeout=5):
    raw_path = os.environ.get("VERI_ADAM_GGUF")
    if not raw_path:
        raise ValueError("Set VERI_ADAM_GGUF to the same local GGUF file passed to llama-server -m")
    path = Path(raw_path).expanduser().resolve(strict=True)
    if not path.is_file():
        raise ValueError("GGUF path is not a file")
    props = request("/props", timeout=timeout)
    reported = props.get("model_path")
    if not reported or not Path(reported).is_absolute() or Path(reported).resolve() != path:
        raise ValueError("llama.cpp loaded model path differs from VERI_ADAM_GGUF; use absolute paths")
    settings = props.get("default_generation_settings", {})
    if props.get("total_slots") != 1 or settings.get("n_ctx", 0) < 4096:
        raise ValueError("Use one llama.cpp slot and at least 4096 context tokens; no context reduction allowed")
    models = request("/v1/models", timeout=timeout)
    if model not in [m.get("id") for m in models.get("data", [])]:
        raise ValueError("Requested llama.cpp model alias is not loaded; no substitution attempted")
    return path, props


def prepare(model):
    started = time.monotonic()
    request("/health")
    path, props = identity(model)
    digest = hashlib.sha256()
    with path.open("rb") as source:
        if source.read(4) != b"GGUF":
            raise ValueError("Model file is not GGUF")
        source.seek(0)
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    actual = digest.hexdigest()
    expected = os.environ.get("VERI_ADAM_MODEL_SHA256")
    if expected and actual != expected.lower():
        raise ValueError("GGUF checksum differs from VERI_ADAM_MODEL_SHA256")
    return {"runtime": "llama.cpp", "model": model, "model_path": str(path),
            "model_sha256": actual, "expected_checksum_supplied": bool(expected),
            "model_bytes": path.stat().st_size, "endpoint": ENDPOINT,
            "server_build": props.get("build_info"), "server_properties": props,
            "wall_time_seconds": time.monotonic() - started,
            "identity_assurance": "local file hash and honest local server metadata; not runtime attestation"}


def infer(model, schema, messages, remaining_ms, repair):
    began = time.monotonic()
    def remaining():
        seconds = min(remaining_ms / 1000, 30) - (time.monotonic() - began)
        if seconds <= 0:
            raise ValueError("No llama.cpp inference budget remains")
        return seconds
    # Recheck loaded path/alias before each inference; never select another model.
    _, props = identity(model, timeout=min(5, remaining()))
    payload = {"model": model, "stream": False, "messages": messages,
               "temperature": 0.1, "max_tokens": 512,
               "chat_template_kwargs": {"enable_thinking": False},
               "response_format": {"type": "json_schema", "json_schema": {
                   "name": "adam_recommendation", "strict": True, "schema": schema}}}
    response = request("/v1/chat/completions", payload, timeout=remaining())
    choices = response.get("choices", [])
    if len(choices) != 1 or choices[0].get("finish_reason") != "stop":
        raise ValueError("Incomplete or truncated llama.cpp structured response")
    content = choices[0].get("message", {}).get("content")
    if not isinstance(content, str) or response.get("model") != model:
        raise ValueError("Invalid llama.cpp content or response model mismatch")
    # Rust validates the seven-field recommendation and owns repair/fallback policy.
    return {"backend": "llama.cpp:" + model, "raw_response": content,
            "metadata": {"runtime": "llama.cpp", "endpoint": ENDPOINT, "request": payload,
                         "request_sha256": hashlib.sha256(json.dumps(payload, separators=(",", ":")).encode()).hexdigest(),
                         "finish_reason": choices[0]["finish_reason"],
                         "usage": response.get("usage"), "timings": response.get("timings"),
                         "server_build": props.get("build_info"), "repair": repair,
                         "wall_time_seconds": time.monotonic() - began}}
