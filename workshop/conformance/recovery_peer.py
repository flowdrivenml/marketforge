"""One loopback Binance subscription, fenced REST bridges and exact D10 observations."""

import json
import re
import select
import socket
import subprocess
import time
from collections.abc import Iterable
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from queue import Queue
from typing import BinaryIO

from workshop.builder.artifact import Artifact
from workshop.builder.depth_peers import frame, receive, upgrade

WAIT = 5
STREAM = "StreamId { subscription: 0, generation: 1 }"


@dataclass(frozen=True)
class Script:
    image: int | None
    error: str | None
    malformed: bool = False


SCRIPTS = {
    "fresh": Script(16, None),
    "stale": Script(7, "Integrity(Unmatched)"),
    "behind_gap": Script(12, "Integrity(Unmatched)"),
    "malformed": Script(
        16, 'Decode(Json(Error("EOF while parsing an object", line: 1, column: 1)))', True
    ),
    "refused": Script(None, "Budget"),
}


@dataclass(frozen=True)
class Initial:
    error: str | None


INITIAL = {
    "early": Initial(None),
    "duplicate_early": Initial("Unconfirmed"),
    "wrong_ack": Initial("Protocol(Correlation)"),
    "expired": Initial("Expired(0)"),
    "capacity": Initial(None),
    "overflow": Initial(
        f"Recovery(Failure {{ attempt: Attempt {{ stream: {STREAM}, request: 0, number: 1 }}, error: Overflow, transmission: Some(Uncertain) }})"
    ),
    "close": Initial("Transport(Closed)"),
}


def script(name: str) -> Script | Initial:
    if name in INITIAL:
        return INITIAL[name]
    if name not in SCRIPTS:
        raise ValueError("Unknown recovery case")
    return SCRIPTS[name]


def _request(peer: socket.socket) -> None:
    peer.settimeout(WAIT)
    with peer.makefile("rb") as request:
        assert request.readline(1024) == b"GET /api/v3/depth?symbol=X&limit=50 HTTP/1.1\r\n"
        for _ in range(32):
            header = request.readline(1024)
            assert header.endswith(b"\r\n")
            if header == b"\r\n":
                break
        else:
            raise AssertionError("Excessive request headers")


def _reply(peer: socket.socket, image: int) -> None:
    body = json.dumps(
        {"lastUpdateId": image, "bids": [["10", "2"]], "asks": [["12", "4"]]}
    ).encode()
    peer.sendall(
        f"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {len(body)}\r\n\r\n".encode()
        + body
    )


def _update(first: int, last: int, quantity: int) -> bytes:
    return frame(
        json.dumps(
            {
                "s": "X",
                "e": "depthUpdate",
                "E": 8,
                "U": first,
                "u": last,
                "b": [["10", str(quantity)]],
                "a": [],
            }
        )
    )


def _fence(ws: socket.socket, stream: BinaryIO, payload: bytes) -> None:
    ws.sendall(payload + frame(b"tail", 9))
    assert receive(stream, 10) == b"tail"


def _bridge(
    ws: socket.socket, stream: BinaryIO, http: socket.socket, image: int, *, malformed: bool = False
) -> None:
    with http.accept()[0] as peer:
        _request(peer)
        update = _update(9, 11, 3) if image == 10 else _update(image, image + 1, 5)
        _fence(ws, stream, update + (frame("{") if malformed else b""))
        _reply(peer, image)


def _initial(
    name: str, ws: socket.socket, stream: BinaryIO, http: socket.socket, lines: Queue[str]
) -> None:
    if name in ("early", "duplicate_early"):
        first = _update(9, 11, 3)
        _fence(ws, stream, first)
        assert not select.select([http], [], [], 0)[0] and lines.empty()
        if name == "duplicate_early":
            ws.sendall(first)
            return
    if name == "expired":
        return
    if name == "wrong_ack":
        ws.sendall(frame('{"id":2,"result":null}'))
        return
    ws.sendall(frame('{"id":1,"result":null}'))
    assert lines.get(timeout=WAIT) == f"recovering {STREAM}"
    with http.accept()[0] as peer:
        _request(peer)
        if name == "early":
            _reply(peer, 10)
            return
        if name == "close":
            ws.sendall(frame(b"", 8))
            assert receive(stream, 8) == b""
        else:
            # One bridge and 127 adjacent updates. Only the last has quantity 7.
            payload = _update(9, 11, 3) + b"".join(
                _update(i, i, 7 if i == 138 else 4) for i in range(12, 139)
            )
            _fence(ws, stream, payload)
            if name == "capacity":
                _reply(peer, 10)
                return
            assert name == "overflow"
            ws.sendall(_update(139, 139, 8))
        # Neither terminal path may await an HTTP response or retry.
        assert peer.recv(1) == b""


def _publication(line: str, ordinal: int, start: int, *, capacity: bool = False) -> str:
    """Check both sides independently of direct/prefix agreement, ignoring only receipt jitter."""
    first, last, bid = (9, 11, 300) if ordinal == 1 else (16, 17, 500)
    if capacity:
        first, last, bid = 138, 138, 700
    assert line.startswith(f"published {STREAM} recovered=true header=Some(Header {{ ")
    assert 'exchange: Binance, market: Spot, name: "depth", symbol: "X"' in line
    assert "revision: 7, native: Base" in line
    assert "coverage: Bounded { bid_floor: Some(1000), ask_ceiling: Some(1200) }" in line
    assert (
        f"sequence: Sequence {{ first: Some({first}), last: Some({last}), previous: None }}" in line
    )
    receipt = re.search(r"received_ns: Some\((\d+)\)", line)
    assert receipt and start <= int(receipt[1]) <= time.time_ns()

    def liquidity(price: int, size: int) -> str:
        # Fixed cents times hundredths of base, expressed in cents.
        return (
            f"Liquidity {{ version: Version {{ stream: 0, generation: 1, ordinal: {ordinal} }}, "
            f"occupied: 1, quantity: {size}, denomination: Base, quote: {price * size // 100}, "
            "quote_scale: 2, complete: false }"
        )

    assert line.endswith(
        f"bid=Present(Level {{ price: 1000, quantity: {bid}, metadata: () }}) "
        "ask=Present(Level { price: 1200, quantity: 400, metadata: () }) changes=None "
        f"analytics=({liquidity(1000, bid)}, {liquidity(1200, 400)})"
    ), line
    return line[: receipt.start()] + line[receipt.end() :]


def _drain(source: Iterable[bytes], lines: Queue[str]) -> None:
    for line in source:
        assert line.endswith(b"\n")
        lines.put(line.decode().removesuffix("\n"))


def check_termination(script: Script | Initial, status: int, stderr: bytes) -> None:
    if script.error is None:
        assert (status, stderr) == (0, b""), (status, stderr)
        return
    if isinstance(script, Initial):
        assert status == 1 and stderr == f"Error: {script.error}\n".encode(), (status, stderr)
        return
    transmission = "Some(NotSent)" if script.image is None else "None"
    expected = (
        f"Error: Recovery(Failure {{ attempt: Attempt {{ stream: {STREAM}, request: 1, "
        f"number: 1 }}, error: {script.error}, transmission: {transmission} }})\n"
    )
    assert status == 1 and stderr == expected.encode(), (status, stderr)


def run(artifact: Artifact, name: str) -> tuple[str, ...]:
    if not __debug__:
        raise RuntimeError("Recovery verification requires assertions")
    scenario = script(name)
    start = time.time_ns()
    lines: Queue[str] = Queue()
    with (
        socket.create_server(("127.0.0.1", 0)) as listener,
        socket.create_server(("127.0.0.1", 0)) as http,
    ):
        listener.settimeout(WAIT)
        http.settimeout(WAIT)
        args = artifact.command(
            f"127.0.0.1:{listener.getsockname()[1]}", http=f"127.0.0.1:{http.getsockname()[1]}"
        )
        with (
            subprocess.Popen(
                args, cwd="/", env={}, stdout=subprocess.PIPE, stderr=subprocess.PIPE
            ) as child,
            ThreadPoolExecutor(max_workers=2) as pool,
        ):
            try:
                assert child.stdout and child.stderr
                output = pool.submit(_drain, child.stdout, lines)
                errors = pool.submit(child.stderr.read)
                with listener.accept()[0] as ws, ws.makefile("rb") as stream:
                    ws.settimeout(WAIT)
                    upgrade(ws, stream)
                    assert json.loads(receive(stream, 1)) == {
                        "id": 1,
                        "method": "SUBSCRIBE",
                        "params": ["x@depth@100ms"],
                    }
                    trace: list[str] = []
                    if isinstance(scenario, Initial):
                        _initial(name, ws, stream, http, lines)
                    else:
                        ws.sendall(frame('{"id":1,"result":null}'))
                        assert lines.get(timeout=WAIT) == f"recovering {STREAM}"
                        _bridge(ws, stream, http, 10)
                        trace = [_publication(lines.get(timeout=WAIT), 1, start)]
                        ws.sendall(
                            frame('{"s":"X","e":"depthUpdate","E":10,"U":15,"u":15,"b":[],"a":[]}')
                        )
                        assert lines.get(timeout=WAIT) == f"invalidated {STREAM}"
                        assert lines.get(timeout=WAIT) == f"recovering {STREAM}"
                        if scenario.image is not None:
                            _bridge(ws, stream, http, scenario.image, malformed=scenario.malformed)
                    status = child.wait(timeout=WAIT)
                    output.result(timeout=WAIT)
                    check_termination(scenario, status, errors.result(timeout=WAIT))
                    if scenario.error is None:
                        trace.append(
                            _publication(
                                lines.get_nowait(),
                                len(trace) + 1,
                                start,
                                capacity=name == "capacity",
                            )
                        )
                    assert lines.get_nowait() == f"invalidated {STREAM}"
                    assert lines.empty() and not stream.read(1)
                    assert not select.select([listener, http], [], [], 0)[0], (
                        "Unexpected extra connection"
                    )
                    return tuple(trace)
            finally:
                if child.poll() is None:
                    child.kill()
                child.wait(timeout=WAIT)
