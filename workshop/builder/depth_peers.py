"""Loopback counterparts of Live depth tests with independent SBE encoders."""

import base64
import hashlib
import json
import select
import socket
import struct
import subprocess
from pathlib import Path
from typing import BinaryIO

from workshop.conformance.sources import LoadedSource

SOURCE = LoadedSource(__file__)


def _frame(payload: str | bytes, opcode: int = 2) -> bytes:
    if isinstance(payload, str):
        opcode, payload = 1, payload.encode()
    size = len(payload)
    length = bytes([size]) if size < 126 else struct.pack(">BH", 126, size)
    return bytes([128 | opcode]) + length + payload


def _receive(stream: BinaryIO, opcode: int) -> bytes:
    kind, length = stream.read(2)
    assert kind == 128 | opcode and length & 128
    size = length & 127
    assert size < 127
    if size == 126:
        size = int.from_bytes(stream.read(2))
    mask = stream.read(4)
    data = stream.read(size)
    assert len(data) == size
    return bytes(b ^ mask[i % 4] for i, b in enumerate(data))


def _headers(stream: BinaryIO) -> bytes:
    data = bytearray()
    while len(data) < 16384:
        line = stream.readline(16384)
        assert line
        data.extend(line)
        if line == b"\r\n":
            return bytes(data)
    raise AssertionError("excessive headers")


def upgrade(ws: socket.socket, stream: BinaryIO, buffered: bytes = b"") -> None:
    headers = _headers(stream)
    (key,) = [
        line.split(b":", 1)[1].strip()
        for line in headers.splitlines()
        if line.lower().startswith(b"sec-websocket-key:")
    ]
    digest = hashlib.sha1(key + b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11", usedforsecurity=False)
    ws.sendall(
        b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
        b"Sec-WebSocket-Accept: " + base64.b64encode(digest.digest()) + b"\r\n\r\n" + buffered
    )


def _subscribe(ws: socket.socket, stream: BinaryIO, buffered: bytes = b"") -> None:
    upgrade(ws, stream, buffered)
    assert isinstance(json.loads(_receive(stream, 1)), dict)


def _image(case: str) -> tuple[str, str | bytes]:
    if case.startswith("bybit"):
        level = 1 if case == "bybit-one" else 50
        return (
            '{"success":true,"ret_msg":"subscribe","op":"subscribe","req_id":"1"}',
            json.dumps(
                {
                    "topic": f"orderbook.{level}.X",
                    "type": "snapshot",
                    "ts": 10,
                    "data": {"s": "X", "u": 7, "seq": 10, "b": [["10", "2"]], "a": [["12", "4"]]},
                }
            ),
        )
    if case.startswith("okx"):
        image = '{"arg":{"channel":"books","instId":"X"},"action":"snapshot","data":[{"asks":[["12","4","0","2"]],"bids":[["10","2","0","3"]],"ts":"10","seqId":10,"prevSeqId":-1}]}'
        if case == "okx-positional":
            image = image.replace(
                '{"channel":"books","instId":"X"}', '[null,null,null,"books","X"]'
            )
        if case == "okx-checksum":
            image = image.replace('"ts"', '"checksum":17,"ts"')
        return '{"id":"1","event":"subscribe","arg":{"channel":"books","instId":"X"}}', image
    levels = struct.pack("<HHqqHHqq", 16, 1, 12, 4, 16, 1, 10, 2)
    if case.startswith("bitget"):
        ack = '{"event":"subscribe","arg":{"instType":"spot","topic":"books50","symbol":"X"}}'
        if case == "bitget-sbe":
            return ack, struct.pack(
                "<4HQQbbQBQB4x", 40, 1001, 1, 5, 8000, 12, 0, 0, 8001, 0, 0, 0
            ) + levels + b"\x01X"
        return (
            ack,
            '{"arg":{"instType":"spot","topic":"books50","symbol":"X"},"action":"snapshot","data":[{"a":[["12","4"]],"b":[["10","2"]],"ts":"8","pseq":0,"seq":12}]}',
        )
    if case in ("gate-sbe", "gate-observation"):
        ack = '{"id":1,"channel":"futures.rpi_order_book","event":"subscribe","error":null,"result":{"status":"success"}}'
        if case == "gate-sbe":
            return ack, struct.pack(
                "<4HqBqqbbB", 28, 4, 1, 1, 230001, 3, 220021, 18, 0, 0, 5
            ) + levels + b"\x16futures.rpi_order_book\x01X"
        return (
            ack,
            '{"channel":"futures.rpi_order_book","event":"all","time_ms":230,"time_us":230001,"result":{"t":220,"t_us":220021,"id":18,"contract":"X","l":"5","asks":[{"p":"12","s":"4"}],"bids":[{"p":"10","s":"2"}]}}',
        )
    assert case in ("gate", "gate-null")
    return (
        '{"id":1,"channel":"spot.obu","event":"subscribe","error":null,"result":{"status":"success"}}',
        '{"channel":"spot.obu","event":"update","result":{"t":72,"s":"ob.X.50","full":true,"u":7,"a":[["12","4"]],"b":[["10","2"]]}}',
    )


def _bridge(
    ws: socket.socket, stream: BinaryIO, http: socket.socket, start: int, bad: bool
) -> None:
    with http.accept()[0] as peer:
        peer.settimeout(5)
        with peer.makefile("rb") as request:
            assert _headers(request).startswith(b"GET /api/v3/depth?symbol=X&limit=50 ")
        update = json.dumps(
            {
                "s": "X",
                "e": "depthUpdate",
                "E": 8,
                "U": start,
                "u": start + 1,
                "b": [["10", "3"]],
                "a": [],
            }
        )
        # The Pong proves the complete replay tail arrived during stalled HTTP.
        ws.sendall(_frame(update) + (_frame("{") if bad else b"") + _frame(b"*", 9))
        assert _receive(stream, 10) == b"*"
        body = json.dumps(
            {"lastUpdateId": start, "bids": [["10", "2"]], "asks": [["12", "4"]]}
        ).encode()
        peer.sendall(
            f"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {len(body)}\r\n\r\n".encode()
            + body
        )


_BOOK_STREAM = "StreamId { subscription: 0, generation: 1 }"
_REFUSALS = {
    "binance-identity": "Integrity(Decode)",
    "binance-tail": (
        f"Recovery(Failure {{ attempt: Attempt {{ stream: {_BOOK_STREAM}, request: 0, number: 1 }}, "
        'error: Decode(Json(Error("EOF while parsing an object", line: 1, column: 1))), '
        "transmission: None })"
    ),
    "gate-null": "Integrity(Decode)",
    "okx-positional": "Integrity(Decode)",
    "okx-checksum": "Integrity(Checksum)",
    "bybit-inexact": "Backpressure",
}


def run_peer(binary: Path, case: str) -> list[str]:
    """Drive one bounded generated executable and check its publication boundary."""
    bridge = case.startswith("binance")
    refusal = _REFUSALS.get(case)
    count = (
        2 if bridge or case in ("gate-null", "okx-reset", "bybit-restart", "bybit-inexact") else 1
    )
    with (
        socket.create_server(("127.0.0.1", 0)) as listener,
        socket.create_server(("127.0.0.1", 0)) as http,
    ):
        listener.settimeout(5)
        http.settimeout(5)
        args = [str(binary), f"127.0.0.1:{listener.getsockname()[1]}", "3000", str(count)]
        if bridge:
            args.append(f"127.0.0.1:{http.getsockname()[1]}")
        with subprocess.Popen(
            args, stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0
        ) as proc:
            prefix = b""
            try:
                with listener.accept()[0] as ws, ws.makefile("rb") as stream:
                    ws.settimeout(5)
                    _subscribe(ws, stream)
                    if bridge:
                        ws.sendall(_frame('{"id":1,"result":null}'))
                        _bridge(ws, stream, http, 10, case == "binance-tail")
                        if case != "binance-tail":
                            assert proc.stdout is not None
                            while b"published " not in prefix:
                                assert select.select([proc.stdout], [], [], 5)[0]
                                line = proc.stdout.readline()
                                assert line
                                prefix += line
                            if case in ("binance-identity", "binance-combined"):
                                outer = "ETH" if case == "binance-identity" else "X"
                                ws.sendall(
                                    _frame(
                                        json.dumps(
                                            {
                                                "stream": "x@depth@100ms",
                                                "s": outer,
                                                "data": {
                                                    "s": "X",
                                                    "e": "depthUpdate",
                                                    "E": 9,
                                                    "U": 12,
                                                    "u": 12,
                                                    "b": [["10", "5"]],
                                                    "a": [],
                                                },
                                            }
                                        )
                                    )
                                )
                            elif case == "binance-gap":
                                ws.sendall(
                                    _frame(
                                        '{"s":"X","e":"depthUpdate","E":10,"U":15,"u":15,"b":[],"a":[]}'
                                    )
                                )
                                _bridge(ws, stream, http, 16, False)
                            else:
                                ws.sendall(
                                    _frame(
                                        '{"s":"X","e":"depthUpdate","E":9,"U":12,"u":12,"b":[["10","5"]],"a":[]}'
                                    )
                                )
                    else:
                        ack, image = _image(case)
                        ws.sendall(_frame(ack) + _frame(image))
                        if case == "okx-reset":
                            ws.sendall(
                                _frame(
                                    '{"arg":{"channel":"books","instId":"X"},"action":"update","data":[{"asks":[],"bids":[["10","5","0","3"]],"ts":"11","seqId":3,"prevSeqId":10}]}'
                                )
                            )
                        if case == "bybit-restart":
                            for update in (
                                '{"topic":"orderbook.50.X","type":"delta","ts":11,"data":{"s":"X","u":8,"seq":11,"b":[["10","7"]],"a":[]}}',
                                '{"topic":"orderbook.50.X","type":"snapshot","ts":9,"data":{"s":"X","u":1,"seq":9,"b":[],"a":[]}}',
                                '{"topic":"orderbook.50.X","type":"snapshot","ts":12,"data":{"s":"X","u":1,"seq":12,"b":[["9","6"]],"a":[]}}',
                            ):
                                ws.sendall(_frame(update))
                        if case == "bybit-inexact":
                            # Valid fixed fields. Their product cannot be represented in cents.
                            ws.sendall(
                                _frame(
                                    '{"topic":"orderbook.50.X","type":"snapshot","ts":12,"data":{"s":"X","u":9,"seq":12,"b":[["9.01","1.01"]],"a":[]}}'
                                )
                            )
                        if case == "gate-null":
                            ws.sendall(
                                _frame(
                                    '{"channel":"spot.obu","event":"update","result":{"t":73,"s":"ob.X.50","U":8,"u":8,"a":null,"b":[["10","3"]]}}'
                                )
                            )
                    output, err = proc.communicate(timeout=6)
            finally:
                if proc.poll() is None:
                    proc.kill()
            transcript = prefix + output
            assert transcript.endswith(b"\n"), (transcript, err)
            lines = transcript.decode().splitlines()
            visible = [s for s in lines if s.startswith(("published ", "observation "))]
            assert lines[-1].startswith("invalidated "), lines
            if refusal is not None:
                assert (proc.returncode, err) == (1, f"Error: {refusal}\n".encode()), (lines, err)
                expected = [f"recovering {_BOOK_STREAM}"] if bridge else []
                if case in ("gate-null", "bybit-inexact", "binance-identity"):
                    assert len(visible) == 1 and visible[0].startswith(f"published {_BOOK_STREAM} ")
                    expected.extend(visible)
                assert lines == [*expected, f"invalidated {_BOOK_STREAM}"], lines
                if bridge:
                    assert not select.select([http], [], [], 0)[0]
                    if visible:
                        assert "analytics=" in visible[0]
                return lines
            assert (proc.returncode, err) == (0, b""), (lines, err)
            assert len(visible) == count, lines
            if bridge:
                assert "recovered=true" in visible[0] and "changes=None" in visible[0]
                assert ("recovered=true" in visible[1]) == (case == "binance-gap")
            return lines


def probe_timeout(
    binary: Path, *, depth: bool, generated: bool, fresh: bool, early_ack: bool = False
) -> None:
    """Compare one unanswered application probe across C04/C06 and D10/D13."""
    with socket.create_server(("127.0.0.1", 0)) as listener:
        listener.settimeout(8)
        peer = f"127.0.0.1:{listener.getsockname()[1]}"
        if depth:
            args = [
                "depth",
                peer,
                "bybit",
                "spot",
                "orderbook",
                "50",
                "20",
                "json",
                "X@7",
                "2",
                "2",
                "50",
                "2",
            ]
            ack, image = _image("bybit")
            frames = _frame(ack) + _frame(image)
            expected = b'{"op":"ping"}'
        else:
            args = ["trades", peer, "bitget", "spot", "json", "2", "BTCUSDT@7"]
            frames = _frame(
                '{"event":"subscribe","arg":{"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"}}'
            )
            expected = b"ping"
        if generated:
            args = [peer, "3000", "2"]
        with subprocess.Popen(
            [binary, *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE
        ) as proc:
            try:
                with listener.accept()[0] as ws, ws.makefile("rb") as stream:
                    ws.settimeout(40)
                    _subscribe(ws, stream, frames if early_ack else b"")
                    if early_ack:
                        output, err = proc.communicate(timeout=5)
                        assert proc.returncode != 0
                        assert (
                            b"Correlation" if generated else b"unmatched or obsolete confirmation"
                        ) in err, err
                        # D13 exposes the mandatory terminal invalidation even
                        # when connection setup fails before any publication.
                        terminal = b"invalidated StreamId { subscription: 0, generation: 1 }\n"
                        assert output == (terminal if generated and depth else b""), output
                        return
                    ws.sendall(frames)
                    assert _receive(stream, 1) == expected
                    if fresh:
                        pong = '{"op":"ping","success":true,"ret_msg":"pong"}' if depth else "pong"
                        ws.sendall(_frame(b"*", 9) + _frame(pong) + _frame(b"+", 9))
                        assert _receive(stream, 10) == b"*"
                        assert _receive(stream, 10) == b"+"
                        assert _receive(stream, 1) == expected
                    # Silence after this probe must terminate this generation.
                    output, err = proc.communicate(timeout=10)
                    assert not stream.read(1), "unexpected extra probe"
            finally:
                if proc.poll() is None:
                    proc.kill()
            assert proc.returncode != 0
            assert (
                b"Heartbeat(Timeout)" if generated else b"heartbeat response deadline elapsed"
            ) in err, err
            if generated and depth:
                assert output.count(b"published ") == 1 and output.count(b"invalidated ") == 1, (
                    output
                )
            else:
                assert not output, output


def trade_close(binary: Path, *, generated: bool, confirmed: bool) -> None:
    """Compare peer Close with a pending and a confirmed subscription."""
    with socket.create_server(("127.0.0.1", 0)) as listener:
        listener.settimeout(8)
        peer = f"127.0.0.1:{listener.getsockname()[1]}"
        args = (
            [peer, "3000", "2"]
            if generated
            else ["trades", peer, "bitget", "spot", "json", "2", "BTCUSDT@7"]
        )
        with subprocess.Popen(
            [binary, *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE
        ) as proc:
            try:
                with listener.accept()[0] as ws, ws.makefile("rb") as stream:
                    ws.settimeout(5)
                    _subscribe(ws, stream)
                    ack = _frame(
                        '{"event":"subscribe","arg":{"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"}}'
                    )
                    ws.sendall((ack if confirmed else b"") + _frame(b"", 8))
                    assert _receive(stream, 8) == b""
                    output, err = proc.communicate(timeout=5)
                    assert not stream.read(1)
            finally:
                if proc.poll() is None:
                    proc.kill()
            if confirmed:
                assert proc.returncode == 0 and b"frames=0 rows=0" in output, (output, err)
            else:
                assert proc.returncode != 0 and not output
                assert (b"Incomplete" if generated else b"closed before confirmation") in err, err


# Shared loopback primitives for composition benchmarking.
frame = _frame
image = _image
receive = _receive
