"""Restrict the Codex OSS client to a preinstalled, tool-capable Ollama tag."""

import json
import re
from collections.abc import Generator
from contextlib import contextmanager
from http.client import HTTPConnection, HTTPException
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from threading import Thread

from pydantic import BaseModel, ValidationError

_HOST = "127.0.0.1"
_PORT = 11434
_LIMIT = 8 * 1024 * 1024


class _Metadata(BaseModel):
    remote_model: str | None = None
    remote_host: str | None = None


class _Tag(_Metadata):
    name: str
    digest: str


class _Inventory(BaseModel):
    models: list[_Tag]


class _Info(_Metadata):
    capabilities: list[str]


def _metadata(path: str, body: bytes | None = None) -> bytes:
    client = HTTPConnection(_HOST, _PORT, timeout=5)
    try:
        client.request("POST" if body else "GET", path, body, {"Content-Type": "application/json"})
        with client.getresponse() as response:
            data = response.read(_LIMIT + 1)
            if response.status != 200 or len(data) > _LIMIT:
                raise ValueError("unavailable Ollama metadata")
            return data
    finally:
        client.close()


def _digest(model: str) -> str:
    if "cloud" in model.lower() or not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9._/-]*:[\w.-]+", model):
        raise ValueError("expected an explicit local Ollama tag")
    try:
        inventory = _Inventory.model_validate_json(_metadata("/api/tags"))
        matches = [item for item in inventory.models if item.name == model]
        if len(matches) != 1 or matches[0].remote_model or matches[0].remote_host:
            raise ValueError("missing, ambiguous or remote Ollama model")
        digest = matches[0].digest
        if not re.fullmatch(r"[a-f0-9]{64}", digest):
            raise ValueError("invalid Ollama model digest")
        info = _Info.model_validate_json(
            _metadata("/api/show", json.dumps({"model": model}).encode())
        )
        if info.remote_host or info.remote_model or "tools" not in info.capabilities:
            raise ValueError("expected local Ollama model with tool support")
        return digest
    except (HTTPException, OSError, ValidationError):
        raise ValueError("cannot verify local Ollama inventory") from None


@contextmanager
def local_endpoint(model: str) -> Generator[tuple[str, str], None, None]:
    """Expose just the selected model. Codex may otherwise pull a missing tag."""
    digest = _digest(model)

    class Handler(BaseHTTPRequestHandler):
        timeout = 10

        def log_message(self, format: str, *args: object) -> None:
            # Never log requests, provider errors or model input.
            pass

        def do_GET(self) -> None:
            if self.path not in {"/api/version", "/api/tags", "/v1/models"}:
                self.send_error(403)
                return
            try:
                payload = _metadata(self.path)
            except (HTTPException, OSError, ValueError):
                self.send_error(502)
                return
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            self.wfile.write(payload)

        def do_POST(self) -> None:
            if self.path != "/v1/responses" or "Transfer-Encoding" in self.headers:
                self.send_error(403)
                return
            try:
                length = int(self.headers.get("Content-Length", "0"))
                if not 0 < length <= _LIMIT:
                    raise ValueError
                body = self.rfile.read(length)
                request = json.loads(body)
                body = json.dumps(request, allow_nan=False).encode()
                if request.get("model") != model or _digest(model) != digest:
                    raise ValueError
            except (ValueError, AttributeError, RecursionError):
                self.send_error(403)
                return

            client = HTTPConnection(_HOST, _PORT, timeout=180)
            try:
                client.request("POST", self.path, body, {"Content-Type": "application/json"})
                with client.getresponse() as response:
                    if response.status != 200:
                        self.send_error(502)
                        return
                    self.send_response(200)
                    self.send_header("Content-Type", response.headers.get_content_type())
                    self.end_headers()
                    while chunk := response.read1(65536):
                        self.wfile.write(chunk)
            except (HTTPException, OSError):
                self.close_connection = True
            finally:
                client.close()

    with ThreadingHTTPServer((_HOST, 0), Handler) as server:
        thread = Thread(target=server.serve_forever, args=(0.05,), daemon=True)
        thread.start()
        try:
            yield f"http://{_HOST}:{server.server_port}/v1", digest
        finally:
            server.shutdown()
            thread.join()
