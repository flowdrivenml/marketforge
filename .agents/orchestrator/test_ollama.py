"""Fake loopback tests. Never call an installed server."""

import json
from collections.abc import Iterator
from http.client import HTTPConnection
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from threading import Thread
from urllib.parse import urlsplit

import pytest

from . import ollama

_MODEL = "qwen:local"
_DIGEST = "1" * 64


@pytest.fixture
def inventory(monkeypatch: pytest.MonkeyPatch) -> Iterator[dict[str, object]]:
    data: dict[str, object] = {
        "/api/tags": {"models": [{"name": _MODEL, "digest": _DIGEST}]},
        "/api/show": {"capabilities": ["tools"]},
        "/api/version": {"version": "0.18.0"},
    }

    class Fake(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            self.send_response(200)
            self.end_headers()
            self.wfile.write(json.dumps(data[self.path]).encode())

        def do_POST(self) -> None:
            body = self.rfile.read(int(self.headers["Content-Length"]))
            if self.path == "/api/show":
                self.do_GET()
                return
            data[self.path] = json.loads(body)
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.end_headers()
            self.wfile.write(b"data: {}\n\n")

    with ThreadingHTTPServer(("127.0.0.1", 0), Fake) as server:
        monkeypatch.setattr(ollama, "_PORT", server.server_port)
        thread = Thread(target=server.serve_forever, args=(0.02,))
        thread.start()
        try:
            yield data
        finally:
            server.shutdown()
            thread.join()


@pytest.mark.parametrize(
    "info", [{"capabilities": []}, {"remote_host": "cloud", "capabilities": ["tools"]}]
)
def test_unusable_model(inventory: dict[str, object], info: dict[str, object]) -> None:
    inventory["/api/show"] = info
    with pytest.raises(ValueError), ollama.local_endpoint(_MODEL):
        pytest.fail("unusable model admitted")


def test_pinned_route(inventory: dict[str, object]) -> None:
    with ollama.local_endpoint(_MODEL) as (endpoint, digest):
        assert digest == _DIGEST
        client = HTTPConnection(urlsplit(endpoint).netloc, timeout=3)
        client.request("GET", "/api/tags")
        assert json.loads(client.getresponse().read()) == inventory["/api/tags"]
        for path, model in [("/api/pull", _MODEL), ("/v1/responses", "other:cloud")]:
            client.request("POST", path, json.dumps({"model": model}))
            assert client.getresponse().status == 403
            assert path not in inventory
        payload = {"model": _MODEL, "stream": True}
        client.request("POST", "/v1/responses", json.dumps(payload))
        assert client.getresponse().read() == b"data: {}\n\n"
        assert inventory.pop("/v1/responses") == payload
        inventory["/api/tags"] = {"models": [{"name": _MODEL, "digest": "2" * 64}]}
        client.request("POST", "/v1/responses", json.dumps(payload))
        assert client.getresponse().status == 403
        assert "/v1/responses" not in inventory
        client.close()
