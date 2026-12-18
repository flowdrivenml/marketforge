"""Loopback OKX depth peers with independent ordinary and RPI expectations."""

import json
import re
import socket
import subprocess
import time
from collections.abc import Generator, Iterable
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack, contextmanager
from dataclasses import dataclass
from queue import Queue
from types import MappingProxyType
from typing import BinaryIO, Literal

from workshop.builder import depth_peers
from workshop.builder.artifact import Artifact
from workshop.builder.depth import Depth, DepthPair, Units
from workshop.conformance.sources import LoadedSource

SOURCE = LoadedSource(__file__)

CHANNELS = ("books", "books-rpi")
ACK_MS = 10000
WAIT = 5
Mode = Literal["none", "direct", "prefix"]
Trace = dict[int, list[str]]


def arg(i: int) -> dict[str, str]:
    return {"channel": CHANNELS[i], "instId": "X"}


def ack(i: int) -> bytes:
    return depth_peers.frame(json.dumps({"id": "1", "event": "subscribe", "arg": arg(i)}))


def data(i: int, seq: int, prev: int, *, fault: str = "") -> bytes:
    image = prev == -1
    bid = (2, 5)[i] if image else (3, 6)[i]
    organic = (0, 2)[i]
    if fault == "organic":
        organic = bid + 1
    if fault == "reserved":
        organic = 1
    body: dict[str, object] = {
        "asks": [["12", ("4", "7")[i], ("0", "3")[i], "2"]] if image else [],
        "bids": [] if seq == prev else [["10", str(bid), str(organic), "3"]],
        "ts": "10" if image else "11",
        "seqId": seq,
        "prevSeqId": prev,
    }
    if fault == "checksum":
        body["checksum"] = 1
    return depth_peers.frame(
        json.dumps({"arg": arg(i), "action": "snapshot" if image else "update", "data": [body]})
    )


@dataclass
class Peer:
    ws: socket.socket
    stream: BinaryIO

    def ping(self) -> None:
        self.ws.sendall(depth_peers.frame(b"barrier", 9))
        assert depth_peers.receive(self.stream, 10) == b"barrier"


def accept(listener: socket.socket, stack: ExitStack, members: tuple[int, ...]) -> dict[int, Peer]:
    peers: dict[int, Peer] = {}
    for _ in members:
        ws = stack.enter_context(listener.accept()[0])
        ws.settimeout(WAIT)
        stream = stack.enter_context(ws.makefile("rb"))
        depth_peers.upgrade(ws, stream)
        request = json.loads(depth_peers.receive(stream, 1))
        (owner,) = [
            i for i in members if request == {"op": "subscribe", "id": "1", "args": [arg(i)]}
        ]
        assert owner not in peers
        peers[owner] = Peer(ws, stream)
    return peers


@contextmanager
def process(
    artifact: Artifact, members: tuple[int, ...], *, pipe: str = "read"
) -> Generator[tuple[dict[int, Peer], subprocess.Popen[bytes]]]:
    with socket.create_server(("127.0.0.1", 0)) as listener, ExitStack() as stack:
        listener.settimeout(WAIT)
        args = artifact.command(f"127.0.0.1:{listener.getsockname()[1]}")
        with subprocess.Popen(
            args, cwd="/", env={}, stdout=subprocess.PIPE, stderr=subprocess.PIPE
        ) as child:
            try:
                assert child.stdout is not None
                if pipe == "closed":
                    child.stdout.close()
                yield accept(listener, stack, members), child
            finally:
                if child.poll() is None:
                    child.kill()
                child.wait(timeout=WAIT)


def check_publication(
    line: str,
    i: int,
    n: int,
    analytics: bool,
    start: int,
    *,
    generation: int = 1,
    image_seq: int = 10,
) -> str:
    matched = re.search(r"received_ns: Some\((\d+)\)", line)
    assert matched and start <= int(matched[1]) <= time.time_ns(), line
    seq, prev = (image_seq, -1) if n == 1 else ((3, 11)[i], 10)
    bid, ask = (200, 500)[i] + (n - 1) * 100, (400, 700)[i]

    def level(price: int, size: int) -> str:
        return f"Level {{ price: {price}, quantity: {size}, metadata: () }}"

    def liquidity(price: int, size: int) -> str:
        # Cents times hundredths of base, expressed in cents on each side.
        return (
            f"Liquidity {{ version: Version {{ stream: {i}, generation: {generation}, ordinal: {n} }}, "
            f"occupied: 1, quantity: {size}, denomination: Base, quote: {price * size // 100}, "
            "quote_scale: 2, complete: false }"
        )

    changes = (
        "Some([Change { side: Bid, price: 1000, "
        f"before: Some({level(1000, bid - 100)}), after: Some({level(1000, bid)}) }}])"
        if analytics and n == 2
        else "None"
    )
    totals = f"({liquidity(1000, bid)}, {liquidity(1200, ask)})" if analytics else "()"
    fixed = "Fixed(2, FixedPointDecoder { scale: 2, domain: NonNegative })"
    assert line == (
        f"published StreamId {{ subscription: {i}, generation: {generation} }} "
        f"recovered={str(generation > 1).lower()} header=Some(Header {{ context: Context {{ "
        "instrument: Instrument { route: Route { exchange: Okx, market: Spot, "
        f'name: "{CHANNELS[i]}", symbol: "X", product: None, depth: Some(400), '
        "interval_ms: Some(100), rest: false, encoding: Json }, revision: 7, native: Base, "
        f"contract: None }}, price: {fixed}, quantity: {fixed}, denomination: Base }}, "
        "coverage: Bounded { bid_floor: Some(1000), ask_ceiling: Some(1200) }, "
        f"source_ns: Some({(9 + n) * 1_000_000}), {matched[0]}, sequence: Sequence {{ "
        f"first: None, last: Some({seq}), previous: Some({prev}) }}, extra: () }}) "
        f"bid=Present({level(1000, bid)}) ask=Present({level(1200, ask)}) "
        f"changes={changes} analytics={totals}"
    ), line
    return line[: matched.start()] + line[matched.end() :]


def run(
    artifact: Artifact, scenario: str, *, members: tuple[int, ...] = (0, 1), analytics: bool = True
) -> Trace:
    if not __debug__:
        raise RuntimeError("The paired oracle requires assertions")
    # Each scripted send waits for the relevant output or protocol barrier.
    # On a joint failure either terminal event may arrive first.
    start = time.time_ns()
    lines: Queue[str] = Queue()
    trace: Trace = {i: [] for i in members}

    def drain(reader: Iterable[bytes]) -> None:
        for line in reader:
            assert line.endswith(b"\n") and line.strip()
            lines.put(line.decode().removesuffix("\n"))
        lines.put("")

    def publish(i: int, n: int) -> None:
        trace[i].append(check_publication(lines.get(timeout=WAIT), i, n, analytics, start))

    def retire(i: int) -> None:
        expected = f"invalidated StreamId {{ subscription: {i}, generation: 1 }}"
        assert lines.get(timeout=WAIT) == expected
        trace[i].append(expected)

    with ThreadPoolExecutor(max_workers=1) as pool, process(artifact, members) as (peers, child):
        assert child.stdout is not None and child.stderr is not None
        reader = pool.submit(drain, child.stdout)

        def begin(i: int) -> None:
            peers[i].ws.sendall(ack(i) + data(i, 10, -1))
            publish(i, 1)
            peers[i].ping()

        def finish(i: int) -> None:
            peers[i].ws.sendall(data(i, 10, 10) + data(i, (3, 11)[i], 10))
            publish(i, 2)
            retire(i)
            assert peers[i].stream.read(1) == b""

        if scenario == "single":
            begin(members[0])
            finish(members[0])
        elif scenario == "rpi-first":
            begin(1)
            finish(1)
            begin(0)
            finish(0)
        elif scenario == "ordinary-first":
            begin(1)
            begin(0)
            finish(0)
            finish(1)
        else:
            owner, _ = FAILURES[scenario]
            other = 1 - owner
            begin(other)
            if scenario == "wrong-ack":
                peers[owner].ws.sendall(ack(other))
            elif scenario != "timeout":
                begin(owner)
                if scenario == "checksum":
                    finish(other)
                if scenario == "close":
                    frame = depth_peers.frame(b"", 8)
                elif scenario == "foreign":
                    frame = data(other, 11, 10)
                else:
                    frame = data(owner, 12, 11 if scenario == "gap" else 10, fault=scenario)
                peers[owner].ws.sendall(frame)

        code = child.wait(timeout=WAIT)
        error = child.stderr.read().decode()
        reader.result(timeout=WAIT)
        if scenario in FAILURES:
            owner, cause = FAILURES[scenario]
            assert code == 1 and error == f'Error: "stream {owner}: {cause}"\n', error
            pending = {
                i for i in members if not trace[i] or not trace[i][-1].startswith("invalidated")
            }
            while pending:
                line = lines.get(timeout=WAIT)
                (idx,) = [
                    i
                    for i in pending
                    if line == f"invalidated StreamId {{ subscription: {i}, generation: 1 }}"
                ]
                pending.remove(idx)
                trace[idx].append(line)
        else:
            assert code == 0 and not error, error
        assert lines.get(timeout=WAIT) == ""
    return trace


FAILURES = MappingProxyType(
    {
        "wrong-ack": (0, "Protocol(Correlation)"),
        "foreign": (1, "Integrity(Decode)"),
        "organic": (1, "Integrity(Decode)"),
        "reserved": (0, "Integrity(Decode)"),
        "gap": (1, "Integrity(Gap)"),
        "checksum": (0, "Integrity(Checksum)"),
        "close": (1, "Transport(Closed)"),
        "timeout": (0, "Expired(0)"),
    }
)


def writer_failure(artifact: Artifact, pipe: str) -> None:
    with process(artifact, (0, 1), pipe=pipe) as (peers, child):
        for i in peers:
            peers[i].ws.sendall(ack(i))
            peers[i].ping()
        peers[0].ws.sendall(data(0, 10, -1))
        if pipe == "stalled":
            # Keep sending linked updates with the cap above the entire burst.
            try:
                for seq in range(11, 1024):
                    peers[0].ws.sendall(data(0, seq, seq - 1))
            except (BrokenPipeError, ConnectionResetError):
                pass
        assert child.wait(timeout=WAIT) != 0 and child.stderr is not None
        error = child.stderr.read().decode()
        assert ("BrokenPipe" if pipe == "closed" else "stream 0: Backpressure") in error, error


def paired(mode: Mode, *, ack_ms: int = ACK_MS, limit: int = 2) -> DepthPair:
    return DepthPair(
        ordinary=Depth(
            venue="okx",
            market="spot",
            feed="books",
            depth=400,
            interval_ms=100,
            symbol="X",
            revision=7,
            native="base",
            price=Units(scale=2),
            quantity=Units(scale=2),
            storage="btree",
            capacity=400,
            frame_limit=limit,
            ack_ms=ack_ms,
            analytics=mode,
            changes=mode != "none",
            quote_scale=2 if mode != "none" else None,
        )
    )
