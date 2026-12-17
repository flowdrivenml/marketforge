"""Absolute burst schedule and independent integer oracle for E08."""

import hashlib
import json
import os
import platform
import socket
import struct
import subprocess
import sys
import time
from pathlib import Path
from time import monotonic_ns as now
from typing import Any

from workshop.benchmarking.composition.build import SPECS, verify_recipes
from workshop.benchmarking.verify_cents import revision
from workshop.builder.depth_peers import frame as _frame
from workshop.builder.depth_peers import image as _image
from workshop.builder.depth_peers import receive, upgrade
from workshop.builder.inputs import file_digest
from workshop.registry.catalog import digest

TRADE = ("bitget-json", "bitget-sbe")


def host_identity() -> str:
    return (
        platform.platform()
        + " peer=10 client=11 "
        + Path("/proc/cpuinfo").read_text().split("model name")[1].splitlines()[0]
    )


def rates(case: str) -> tuple[int, ...]:
    return (10000, 50000, 500000) if case in TRADE else (1000, 10000)


def trade(case: str) -> bytes:
    if case == "bitget-json":
        return _frame(
            '{"action":"update","arg":{"instType":"spot","symbol":"BTCUSDT","topic":"publicTrade"},"data":[{"S":"sell","T":"14","i":"1","p":"12.34","symbol":"BTCUSDT","v":"0.123"},{"S":"buy","T":"15","i":"2","p":"12.35","symbol":"BTCUSDT","v":"0.124"}],"ts":16}'
        )
    block = struct.pack("<4HbbQ6xHH", 16, 1003, 1, 5, -2, -3, 16000, 40, 2)
    for i in range(2):
        block += struct.pack("<4QB7x", 14000 + i * 1000, i + 1, 1234 + i, 123 + i, 1 - i)
    return _frame(block + b"\x07BTCUSDT")


def workload(case: str, n: int) -> tuple[bytes, list[bytes], list[int]]:
    if case in TRADE:
        ack = '{"event":"subscribe","arg":{"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"}}'
        return (
            _frame(ack),
            [trade(case)] * n,
            [(i + 1) * (1234 * 123 + 1235 * 124) for i in range(n)],
        )
    ack, _ = _image("bybit-one" if case == "bybit-observe" else case)
    frames: list[bytes] = []
    values: list[int] = []
    for i in range(n):
        qty = 2 + i % 4
        if case == "okx-reset":
            # Linked update. Exercise backward sequence in a separate control.
            frame = {
                "arg": {"channel": "books", "instId": "X"},
                "action": "update" if i else "snapshot",
                "data": [
                    {
                        "asks": [] if i else [["12", "4", "0", "2"]],
                        "bids": [["10", str(qty), "0", "3"]],
                        "ts": str(i + 10),
                        "seqId": i + 10,
                        "prevSeqId": i + 9 if i else -1,
                    }
                ],
            }
        else:
            # BybitCross edits are unverified. Only images authorize queries.
            depth = 1 if case == "bybit-observe" else 50
            frame = {
                "topic": f"orderbook.{depth}.X",
                "type": "snapshot",
                "ts": 10 + i,
                "data": {
                    "s": "X",
                    "u": 7 + i,
                    "seq": 10 + i,
                    "b": [["10", str(qty)]],
                    "a": [["12", "4"]],
                },
            }
        frames.append(_frame(json.dumps(frame, separators=(",", ":"))))
        value = 480000 * 10000000 + 100000 * qty
        if case in ("bybit-direct", "bybit-prefix", "okx-reset"):
            for p, q in ((10, qty), (12, 4)):
                value = (value * 1000000 + 100 * p * q) * 1000 + 100 * q
        values.append(value)
    return _frame(ack), frames, values


def trial(binary: Path, case: str, rate: int, mode: str) -> dict[str, Any]:
    warm, count = (1024, 32768) if case in TRADE else (256, 4096)
    if mode in ("close", "delay", "reset", "error"):
        warm, count = 16, 32
    n = count + warm
    ack, frames, values = workload(case, n)
    if mode == "reset":
        frames[-1] = _frame(
            '{"arg":{"channel":"books","instId":"X"},"action":"update","data":[{"asks":[],"bids":[["10","5","0","3"]],"ts":"57","seqId":3,"prevSeqId":56}]}'
        )
    chunks = [b"".join(frames[i : i + 16]) for i in range(0, n, 16)]
    checksum = hashlib.sha256(ack + b"".join(chunks)).hexdigest()
    stamps: list[tuple[int, int]] = []
    with socket.create_server(("127.0.0.1", 0)) as listener:
        listener.settimeout(8)
        limit = n + int(mode in ("close", "error"))
        env = {"WARMUP": str(warm)}
        if mode == "delay":
            env["DELAY"] = "1"
        cold = now()
        with subprocess.Popen(
            [
                "taskset",
                "-c",
                "11",
                binary,
                f"127.0.0.1:{listener.getsockname()[1]}",
                "5000",
                str(limit),
            ],
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        ) as proc:
            try:
                with listener.accept()[0] as ws, ws.makefile("rb") as stream:
                    connect = now()
                    ws.settimeout(10)
                    ws.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
                    upgrade(ws, stream)
                    upgraded = now()
                    request = json.loads(receive(stream, 1))
                    if case in TRADE:
                        assert request == {
                            "args": [
                                {"instType": "spot", "symbol": "BTCUSDT", "topic": "publicTrade"}
                            ],
                            "op": "subscribe",
                        }
                    elif case == "okx-reset":
                        assert request == {
                            "args": [{"channel": "books", "instId": "X"}],
                            "id": "1",
                            "op": "subscribe",
                        }
                    else:
                        depth = 1 if case == "bybit-observe" else 50
                        assert request == {
                            "args": [f"orderbook.{depth}.X"],
                            "op": "subscribe",
                            "req_id": "1",
                        }
                    if mode == "cancel":
                        proc.kill()
                        assert proc.wait(timeout=5) == -9 and not stream.read(1)
                        return {"terminated": True, "admitted": 0, "committed": 0}
                    subscribed = now()
                    ws.sendall(ack)
                    epoch = now() + 2_000_000
                    for j, chunk in enumerate(chunks):
                        due = epoch + j * 16 * 10**9 // rate
                        remaining = due - now()
                        if remaining > 300000:
                            time.sleep((remaining - 200000) / 1e9)
                        while now() < due:
                            pass
                        sent = now()
                        ws.sendall(chunk)
                        stamps.extend([(due, sent)] * 16)
                    if case in TRADE and mode not in ("close", "error"):
                        assert receive(stream, 8) == b""
                        ws.sendall(_frame(b"", 8))
                    if mode == "close":
                        ws.sendall(_frame(b"", 8))
                    if mode == "error":
                        ws.sendall(_frame("{"))
                    output, error = proc.communicate(timeout=10)
            except OSError as exc:
                raise RuntimeError(proc.communicate(timeout=3)[1]) from exc
            finally:
                if proc.poll() is None:
                    proc.kill()
    if mode == "close" and case not in TRADE:
        assert proc.returncode and b"Closed" in error, error
    else:
        assert (proc.returncode != 0) == (mode == "error"), error
    if mode == "error":
        assert b"Decode" in error, error
    header, *body = output.splitlines()
    allocations, peak, retained, invalidated, clock, observer = map(int, header.split())
    assert invalidated == int(case not in TRADE), invalidated
    rows: list[list[int]] = []
    actual: list[int] = []
    for stamp, line, value in zip(stamps, body, values, strict=True):
        receipt, start, end, observed = map(int, line.split())
        assert observed == value, (observed, value)
        assert stamp[0] <= stamp[1] <= receipt <= start <= end
        rows.append([*stamp, receipt, start, end])
        actual.append(observed)
    if mode == "delay":
        assert rows[warm][4] - rows[warm][3] >= 10000000
    return {
        "terminal": "ok",
        "mode": mode,
        "expected": digest(values),
        "actual": digest(actual),
        "workload": digest([checksum, rate, warm, count, 16]),
        "rows": rows[warm:],
        "allocations": allocations,
        "peak": peak,
        "retained": retained,
        "clock_ns": clock,
        "observer_ns": observer,
        "offered": count,
        "admitted": count,
        "committed": count,
        "refused": 0,
        "unfinished": 0,
        "diagnostic": error.decode(),
        "warmup_ns": rows[warm - 1][-1] - epoch,
        "cold_ns": connect - cold,
        "upgrade_ns": upgraded - connect,
        "subscription_ns": subscribed - upgraded,
        "invalidated": invalidated,
    }


def eligible(out: Path) -> None:
    if any(out.glob("*.failed")):
        raise ValueError("Failed or interrupted campaign requires a new run directory")


def main(out: Path, check: bool) -> None:
    eligible(out)
    if (out / "manifest.json").exists():
        raise ValueError("Existing campaign cannot be rerun")
    # Exclusive and fail-closed even on cancellation or process termination.
    marker = out / "attempt.failed"
    marker.touch(exist_ok=False)
    if check:
        # Invalidate the whole declared inventory before the first peer
        # starts, including arms after a possible failing control.
        for case in SPECS:
            for arm in ("generated", "hand"):
                (out / f"{case}-{arm}.check").unlink(missing_ok=True)
    _execute(out, check)
    marker.unlink()


def _execute(out: Path, check: bool) -> None:
    if not __debug__:
        raise RuntimeError("The composition oracle requires assertions")
    if not check:
        verify_recipes(out)
    builds = json.loads((out / "builds.json").read_text())
    trials: list[dict[str, Any]] = []
    manifest = {
        "builds": builds,
        "trials": trials,
        "revision": revision() if not check else None,
        "flags": "release locked offline",
        "host": host_identity(),
    }
    os.sched_setaffinity(0, {10})
    for b in builds:
        binary = out / b["binary"]
        case = b["case"]
        assert file_digest(binary) == b["binary_sha256"]
        path = out / (binary.name + ".check")
        if check:
            print("checking", binary.name, flush=True)
            data = trial(binary, case, 500000, "check")
            data.pop("rows")
            for mode in ["delay", "close", "error", "cancel"] + (
                ["reset"] if case == "okx-reset" else []
            ):
                data[mode] = trial(binary, case, 50000, mode)
            data.update(binding=b["binding"], binary_sha256=b["binary_sha256"])
            path.write_text(json.dumps(data))
        control = json.loads(path.read_text())
        if (
            control["binary_sha256"] != b["binary_sha256"]
            or control["binding"] != b["binding"]
            or control["terminal"] != "ok"
            or control["expected"] != control["actual"]
        ):
            raise ValueError(f"Stale preflight for {binary.name}")
        b["conformance"] = file_digest(path)
    if check:
        return
    for run in (1, 2, 3):
        for b in builds if run % 2 else builds[::-1]:
            binary = out / b["binary"]
            case = b["case"]
            for rate in rates(case):
                path = out / f"{binary.name}-{rate}-{run}.json"
                print(path.name, flush=True)
                try:
                    data = trial(binary, case, rate, "sample")
                except Exception as exc:
                    (out / (path.name + ".failed")).write_text(repr(exc))
                    raise
                entry = {
                    "case": case,
                    "arm": b["arm"],
                    "rate": rate,
                    "run": run,
                    "workload": data["workload"],
                }
                data.update(entry, binding=b["binding"], binary_sha256=b["binary_sha256"])
                with path.open("x") as f:
                    json.dump(data, f)
                trials.append({**entry, "file": path.name, "sha256": file_digest(path)})
                (out / "manifest.json").write_text(json.dumps(manifest))


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[2] not in ("check", "measure"):
        raise SystemExit("Expected DIRECTORY check|measure")
    main(Path(sys.argv[1]).resolve(), sys.argv[2] == "check")
