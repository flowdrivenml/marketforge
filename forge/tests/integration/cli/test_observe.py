"""One-shot CLI inspection including real offline Rust outputs when built."""

import json
import os
import socket
import subprocess
import time
from pathlib import Path
from typing import Any

import pytest

from forge.cli.main import main


def test_observation_is_local_and_read_only(
    workspace: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    marker = workspace / "complete-v1"
    args = ["--project-root", str(workspace), "runs", "observe", str(marker)]
    marker.write_text(
        '{"operation":"record-fixture","source":"loopback","accepted":5,'
        '"committed":5,"confirmed":true,"writer":"finished","depth_segments":2,'
        '"native_coverage":"unknown","durable":false}'
    )
    original = marker.read_bytes()
    assert main(args) == 0
    output = capsys.readouterr().out
    assert "Committed" in output and "liveness and ownership are unchecked" in output
    assert marker.read_bytes() == original
    marker.write_text("invalid-sensitive-text")
    assert main(["--json", *args]) == 2
    error = capsys.readouterr()
    assert not error.out and "invalid-sensitive-text" not in error.err
    assert json.loads(error.err)["error"]


@pytest.mark.engine
def test_observe_real_bootstrap_and_trade_session(
    workspace: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    from workshop.builder.depth_peers import frame, receive, upgrade

    if not (directory := os.getenv("MF_OBSERVATION_BIN")):
        pytest.skip(
            "Set MF_OBSERVATION_BIN to the offline bootstrap-fixture and observability build directory"
        )
    live = Path(directory).resolve() / "marketforge-live"
    collector = live.with_name("marketforge-collector")

    def read(path: Path) -> dict[str, Any]:
        assert main(["--project-root", str(workspace), "--json", "runs", "observe", str(path)]) == 0
        return json.loads(capsys.readouterr().out)

    root = workspace / "capture"
    subprocess.run([collector, "record-fixture", root], timeout=15, check=True, capture_output=True)
    capture = read(root / "complete-v1")
    assert capture["kind"] == "collector" and capture["committed"] == 5
    output = subprocess.run(
        [live, "bootstrap-fixture", root], timeout=15, check=True, capture_output=True
    )
    report = workspace / "handover.json"
    report.write_bytes(output.stdout)
    handover = read(report)
    assert handover["kind"] == "bootstrap" and handover["applied_count"] == 8
    assert handover["bar_count"] == 2 and handover["depth_sequence"] == 4

    reports = workspace / "telemetry"
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen(1)
        listener.settimeout(5)
        peer = f"127.0.0.1:{listener.getsockname()[1]}"
        command = [
            str(live),
            "trades",
            "--reports",
            str(reports),
            peer,
            "bitget",
            "spot",
            "json",
            "2",
            "BTCUSDT@7",
        ]
        with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
            try:
                with listener.accept()[0] as ws, ws.makefile("rb") as stream:
                    ws.settimeout(5)
                    upgrade(ws, stream)
                    assert receive(stream, 1)
                    arg = dict(instType="spot", topic="publicTrade", symbol="BTCUSDT")
                    ack = json.dumps(dict(event="subscribe", arg=arg))
                    trade = dict(symbol="BTCUSDT", i="1", T="14", p="12.34", v="0.123", S="sell")
                    payload = json.dumps(dict(action="update", arg=arg, ts=16, data=[trade]))
                    ws.sendall(frame(ack) + frame(payload))
                    deadline = time.monotonic() + 4
                    while time.monotonic() < deadline:
                        if (reports / "health.json").exists():
                            sample = read(reports / "health.json")
                            if sample["recorded_ready"]:
                                assert sample["rows"] == 1 and sample["recorded_connected"] is True
                                break
                        time.sleep(0.1)
                    else:
                        pytest.fail("No ready trade observation")
                    following = dict(trade, i="2", T="17")
                    ws.sendall(
                        frame(json.dumps(dict(action="update", arg=arg, ts=18, data=[following])))
                    )
                    ws.sendall(frame(receive(stream, 8), 8))
                    _, error = child.communicate(timeout=6)
                    assert child.returncode == 0, error
            finally:
                if child.poll() is None:
                    child.kill()
                child.wait(timeout=5)
    for name in ("health", "shutdown"):
        observed = read(reports / f"{name}.json")
        assert observed["kind"] == name and observed["pid"] == child.pid
        assert observed["rows"] == observed["frames"] == 2
        assert observed["recorded_ready"] is False and observed["recorded_running"] is False
