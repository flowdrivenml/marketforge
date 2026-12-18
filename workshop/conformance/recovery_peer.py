"""One loopback Binance or Bybit subscription, fenced REST bridges and exact D10 observations."""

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
from threading import Timer
from types import MappingProxyType
from typing import BinaryIO

from workshop.builder.artifact import Artifact
from workshop.builder.depth_peers import frame, receive, upgrade
from workshop.conformance import bybit_reset
from workshop.conformance.sources import LoadedSource

SOURCE = LoadedSource(__file__)

WAIT = 5
SCRIPT_TIMEOUT = 30
STREAM = "StreamId { subscription: 0, generation: 1 }"


@dataclass(frozen=True)
class Script:
    image: int | None
    error: str | None
    malformed: bool = False


SCRIPTS = MappingProxyType(
    {
        "fresh": Script(16, None),
        "stale": Script(7, "Integrity(Unmatched)"),
        "behind_gap": Script(12, "Integrity(Unmatched)"),
        "malformed": Script(
            16, 'Decode(Json(Error("EOF while parsing an object", line: 1, column: 1)))', True
        ),
        "refused": Script(None, "Budget"),
    }
)


@dataclass(frozen=True)
class Initial:
    error: str | None


INITIAL = MappingProxyType(
    {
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
)


type Scenario = Script | Initial | bybit_reset.Reset


def script(name: str) -> Scenario:
    if name in bybit_reset.SCRIPTS:
        return bybit_reset.SCRIPTS[name]
    if name in bybit_reset.HANDOFF:
        return bybit_reset.HANDOFF[name]
    if name in INITIAL:
        return INITIAL[name]
    if name not in SCRIPTS:
        raise ValueError("Unknown recovery case")
    return SCRIPTS[name]


def expect_request(peer: socket.socket, route: str = "/api/v3/depth?symbol=X&limit=50") -> None:
    peer.settimeout(WAIT)
    with peer.makefile("rb") as request:
        assert request.readline(1024) == f"GET {route} HTTP/1.1\r\n".encode()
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
    respond(peer, body)


def respond(peer: socket.socket, body: bytes) -> None:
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


def fence(ws: socket.socket, stream: BinaryIO, payload: bytes) -> None:
    ws.sendall(payload + frame(b"tail", 9))
    assert receive(stream, 10) == b"tail"


def _bridge(
    ws: socket.socket, stream: BinaryIO, http: socket.socket, image: int, *, malformed: bool = False
) -> None:
    with http.accept()[0] as peer:
        expect_request(peer)
        update = _update(9, 11, 3) if image == 10 else _update(image, image + 1, 5)
        fence(ws, stream, update + (frame("{") if malformed else b""))
        _reply(peer, image)


def _reset(
    name: str,
    scenario: bybit_reset.Reset,
    ws: socket.socket,
    stream: BinaryIO,
    http: socket.socket,
    lines: Queue[str],
    start: int,
) -> list[str]:
    def bridge(image: bybit_reset.Position, delta: bybit_reset.Position) -> None:
        assert lines.get(timeout=WAIT) == f"recovering {STREAM}"
        with http.accept()[0] as peer:
            expect_request(peer, bybit_reset.ROUTE)
            fence(ws, stream, bybit_reset.delta(delta))
            respond(peer, bybit_reset.image(image))

    assert json.loads(receive(stream, 1)) == {
        "op": "subscribe",
        "args": ["orderbook.full.X"],
        "req_id": "1",
    }
    fence(ws, stream, b"")
    assert not select.select([http], [], [], 0)[0] and lines.empty()
    ws.sendall(frame('{"success":true,"ret_msg":"subscribe","op":"subscribe","req_id":"1"}'))
    bridge(bybit_reset.INITIAL, bybit_reset.INITIAL)
    first = _publication(lines.get(timeout=WAIT), 1, start, bybit=True)
    ws.sendall(bybit_reset.delta(bybit_reset.RESET))
    assert lines.get(timeout=WAIT) == f"invalidated {STREAM}"
    if scenario.image is None:
        assert lines.get(timeout=WAIT) == f"recovering {STREAM}"
        if name == "replacement_close":
            with http.accept()[0] as peer:
                expect_request(peer, bybit_reset.ROUTE)
                ws.sendall(frame(b"", 8))
                assert receive(stream, 8) == b""
                assert peer.recv(1) == b""
    else:
        assert scenario.delta is not None
        bridge(scenario.image, scenario.delta)
    trace = [first]
    if name == "incremental_handoff":
        trace.append(_publication(lines.get(timeout=WAIT), 2, start, bybit=True))
        ws.sendall(bybit_reset.delta((3, 35), bid="7"))
    return trace


def _initial(
    name: str, ws: socket.socket, stream: BinaryIO, http: socket.socket, lines: Queue[str]
) -> None:
    if name in ("early", "duplicate_early"):
        first = _update(9, 11, 3)
        fence(ws, stream, first)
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
        expect_request(peer)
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
            fence(ws, stream, payload)
            if name == "capacity":
                _reply(peer, 10)
                return
            assert name == "overflow"
            ws.sendall(_update(139, 139, 8))
        # Neither terminal path may await an HTTP response or retry.
        assert peer.recv(1) == b""


def _publication(
    line: str, ordinal: int, start: int, *, capacity: bool = False, bybit: bool = False
) -> str:
    """Check both sides independently of direct/prefix agreement, ignoring only receipt jitter."""
    incremental = bybit and ordinal == 3
    recovered = "false" if incremental else "true"
    assert line.startswith(f"published {STREAM} recovered={recovered} header=Some(Header {{ "), line
    if bybit:
        assert 'exchange: Bybit, market: Spot, name: "orderbook.full", symbol: "X"' in line, line
        # Engine sequence constrains the bridge but is absent from the published header.
        last, bid = {1: (12, 200), 2: (2, 500), 3: (3, 700)}[ordinal]
        assert (
            f"sequence: Sequence {{ first: None, last: Some({last}), previous: None }}" in line
        ), line
        assert f"source_ns: Some({71000000 if incremental else 70000000})" in line, line
    else:
        first, last, bid = (9, 11, 300) if ordinal == 1 else (16, 17, 500)
        if capacity:
            first, last, bid = 138, 138, 700
        assert 'exchange: Binance, market: Spot, name: "depth", symbol: "X"' in line
        assert (
            f"sequence: Sequence {{ first: Some({first}), last: Some({last}), previous: None }}"
            in line
        )
    assert "revision: 7, native: Base" in line
    assert "coverage: Bounded { bid_floor: Some(1000), ask_ceiling: Some(1200) }" in line
    receipt = re.search(r"received_ns: Some\((\d+)\)", line)
    assert receipt and start <= int(receipt[1]) <= time.time_ns()

    def liquidity(price: int, size: int) -> str:
        # Fixed cents times hundredths of base, expressed in cents.
        return (
            f"Liquidity {{ version: Version {{ stream: 0, generation: 1, ordinal: {ordinal} }}, "
            f"occupied: 1, quantity: {size}, denomination: Base, quote: {price * size // 100}, "
            "quote_scale: 2, complete: false }"
        )

    changes = (
        "Some([Change { side: Bid, price: 1000, "
        "before: Some(Level { price: 1000, quantity: 500, metadata: () }), "
        "after: Some(Level { price: 1000, quantity: 700, metadata: () }) }])"
        if incremental
        else "None"
    )
    assert line.endswith(
        f"bid=Present(Level {{ price: 1000, quantity: {bid}, metadata: () }}) "
        f"ask=Present(Level {{ price: 1200, quantity: 400, metadata: () }}) changes={changes} "
        f"analytics=({liquidity(1000, bid)}, {liquidity(1200, 400)})"
    ), line
    return line[: receipt.start()] + line[receipt.end() :]


def _drain(source: Iterable[bytes], lines: Queue[str]) -> None:
    for line in source:
        assert line.endswith(b"\n")
        lines.put(line.decode().removesuffix("\n"))


def check_termination(script: Scenario, status: int, stderr: bytes) -> None:
    if script.error is None:
        assert (status, stderr) == (0, b""), (status, stderr)
        return
    if isinstance(script, Initial) or script.error == "Transport(Closed)":
        assert status == 1 and stderr == f"Error: {script.error}\n".encode(), (status, stderr)
        return
    transmission = "Some(NotSent)" if script.image is None else "None"
    expected = (
        f"Error: Recovery(Failure {{ attempt: Attempt {{ stream: {STREAM}, request: 1, "
        f"number: 1 }}, error: {script.error}, transmission: {transmission} }})\n"
    )
    assert status == 1 and stderr == expected.encode(), (status, stderr)


def _binance(
    name: str,
    scenario: Script | Initial,
    ws: socket.socket,
    stream: BinaryIO,
    http: socket.socket,
    lines: Queue[str],
    start: int,
) -> list[str]:
    assert json.loads(receive(stream, 1)) == {
        "id": 1,
        "method": "SUBSCRIBE",
        "params": ["x@depth@100ms"],
    }
    if isinstance(scenario, Initial):
        _initial(name, ws, stream, http, lines)
        return []
    ws.sendall(frame('{"id":1,"result":null}'))
    assert lines.get(timeout=WAIT) == f"recovering {STREAM}"
    _bridge(ws, stream, http, 10)
    trace = [_publication(lines.get(timeout=WAIT), 1, start)]
    ws.sendall(frame('{"s":"X","e":"depthUpdate","E":10,"U":15,"u":15,"b":[],"a":[]}'))
    assert lines.get(timeout=WAIT) == f"invalidated {STREAM}"
    assert lines.get(timeout=WAIT) == f"recovering {STREAM}"
    if scenario.image is not None:
        _bridge(ws, stream, http, scenario.image, malformed=scenario.malformed)
    return trace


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
            watchdog = Timer(SCRIPT_TIMEOUT, child.kill)
            watchdog.start()
            try:
                assert child.stdout and child.stderr
                output = pool.submit(_drain, child.stdout, lines)
                errors = pool.submit(child.stderr.read)
                with listener.accept()[0] as ws, ws.makefile("rb") as stream:
                    ws.settimeout(WAIT)
                    upgrade(ws, stream)
                    if isinstance(scenario, bybit_reset.Reset):
                        trace = _reset(name, scenario, ws, stream, http, lines, start)
                    else:
                        trace = _binance(name, scenario, ws, stream, http, lines, start)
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
                                bybit=isinstance(scenario, bybit_reset.Reset),
                            )
                        )
                    assert lines.get_nowait() == f"invalidated {STREAM}"
                    assert lines.empty() and not stream.read(1)
                    assert not select.select([listener, http], [], [], 0)[0], (
                        "Unexpected extra connection"
                    )
                    return tuple(trace)
            finally:
                watchdog.cancel()
                watchdog.join()
                if child.poll() is None:
                    child.kill()
                child.wait(timeout=WAIT)
