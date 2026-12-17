"""Loopback OKX depth peers with independent ordinary and RPI expectations."""

import asyncio
import json
import os
import re
import socket
import subprocess
import tempfile
import time
from collections.abc import Generator, Iterable
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack, contextmanager
from dataclasses import dataclass
from queue import Queue
from typing import BinaryIO, Literal

import pytest

from workshop.builder import depth_peers
from workshop.builder.artifact import Artifact, build
from workshop.builder.depth import Depth, DepthPair
from workshop.builder.inputs import file_digest
from workshop.builder.plan import resolve
from workshop.builder.test_depth import BASE
from workshop.conformance.evidence import canonical
from workshop.registry.catalog import digest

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


def check_publication(line: str, i: int, n: int, analytics: bool, start: int) -> str:
    matched = re.search(r"received_ns: Some\((\d+)\)", line)
    assert matched and start <= int(matched[1]) <= time.time_ns(), line
    assert line.startswith(
        f"published StreamId {{ subscription: {i}, generation: 1 }} recovered=false "
    )
    assert f'name: "{CHANNELS[i]}", symbol: "X"' in line and "revision: 7, native: Base" in line
    assert "coverage: Bounded { bid_floor: Some(1000), ask_ceiling: Some(1200) }" in line
    seq, prev = (10, -1) if n == 1 else ((3, 11)[i], 10)
    assert f"last: Some({seq}), previous: Some({prev})" in line
    assert f"source_ns: Some({(9 + n) * 1_000_000})" in line
    bid, ask = (200, 500)[i] + (n - 1) * 100, (400, 700)[i]
    assert f"bid=Present(Level {{ price: 1000, quantity: {bid}," in line
    assert f"ask=Present(Level {{ price: 1200, quantity: {ask}," in line
    if analytics and n == 2:
        assert "changes=Some([Change { side: Bid, price: 1000," in line
        assert f"before: Some(Level {{ price: 1000, quantity: {bid - 100}," in line
        assert f"after: Some(Level {{ price: 1000, quantity: {bid}," in line
        assert line.count("Change {") == 1
    else:
        assert "changes=None" in line
    if analytics:
        version = f"stream: {i}, generation: 1, ordinal: {n} }}"
        for quantity, quote in ((bid, 10 * bid), (ask, 12 * ask)):
            assert (
                f"{version}, occupied: 1, quantity: {quantity}, denomination: Base, "
                f"quote: {quote}, quote_scale: 2, complete: false"
            ) in line
    else:
        assert line.endswith("analytics=()")
    return line[: matched.start()] + line[matched.end() :]


def run(
    artifact: Artifact, scenario: str, *, members: tuple[int, ...] = (0, 1), analytics: bool = True
) -> Trace:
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
            assert code != 0 and f"stream {owner}: {cause}" in error, error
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


FAILURES = {
    "wrong-ack": (0, "Protocol(Correlation)"),
    "foreign": (1, "Integrity(Decode)"),
    "organic": (1, "Integrity(Decode)"),
    "reserved": (0, "Integrity(Decode)"),
    "gap": (1, "Integrity(Gap)"),
    "checksum": (0, "Integrity(Checksum)"),
    "close": (1, "Transport(Closed)"),
    "timeout": (0, "Expired(0)"),
}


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
        ordinary=BASE.model_copy(
            update={
                "venue": "okx",
                "feed": "books",
                "depth": 400,
                "interval_ms": 100,
                "capacity": 400,
                "frame_limit": limit,
                "ack_ms": ack_ms,
                "analytics": mode,
                "changes": mode != "none",
                "quote_scale": 2 if mode != "none" else None,
            }
        )
    )


def evidence(a: Artifact, scenarios: list[str], controls: tuple[Artifact, ...] = ()) -> None:
    def identity(item: Artifact) -> dict[str, object]:
        assert file_digest(item.executable) == item.sha256
        return {
            "specification": item.plan.specification.model_dump(mode="json"),
            "plan": item.plan.identity,
            "assessment": file_digest(item.assessment),
            "build": item.build,
            "executable": item.sha256,
        }

    record = canonical(
        {
            "case": "paired-depth",
            "scenarios": scenarios,
            "driver": file_digest(__file__),
            "framing": file_digest(depth_peers.__file__),
            "pair": identity(a),
            "controls": [identity(c) for c in controls],
            "passed": True,
        }
    )
    print(record)
    with tempfile.NamedTemporaryFile(dir=a.assessment.parent, mode="w") as staging:
        staging.write(record)
        staging.flush()
        target = a.assessment.parent / f"case-{digest(record)}.json"
        try:
            os.link(staging.name, target)
        except FileExistsError:
            assert target.read_text() == record


def release(spec: Depth | DepthPair) -> Artifact:
    return asyncio.run(build(asyncio.run(resolve(spec))))


def test_paired_depth() -> None:
    prior = None
    modes: tuple[Mode, ...] = ("none", "direct", "prefix")
    for mode in modes:
        spec = paired(mode)
        pair = release(spec)
        singles = tuple(release(member) for member in spec.members)
        expected: Trace = {}
        for i, control in enumerate(singles):
            expected.update(run(control, "single", members=(i,), analytics=mode != "none"))
        scenarios = ["rpi-first", "ordinary-first"]
        for scenario in scenarios:
            assert run(pair, scenario, analytics=mode != "none") == expected
        if mode == "direct":
            prior = expected
        elif mode == "prefix":
            assert prior == expected
        evidence(pair, scenarios, singles)


@pytest.fixture(scope="module")
def prefix_pair() -> Artifact:
    return release(paired("prefix"))


@pytest.mark.parametrize("scenario", FAILURES)
def test_depth_failure(scenario: str, prefix_pair: Artifact) -> None:
    pair = release(paired("prefix", ack_ms=500)) if scenario == "timeout" else prefix_pair
    run(pair, scenario)
    evidence(pair, [scenario])


@pytest.mark.parametrize("pipe", ["closed", "stalled"])
def test_depth_writer(pipe: str) -> None:
    pair = release(paired("prefix", limit=2048))
    writer_failure(pair, pipe)
    evidence(pair, [pipe])
