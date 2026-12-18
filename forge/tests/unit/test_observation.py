"""One-file operational evidence, separate from process ownership and current state."""

import json
import os
from pathlib import Path
from unittest.mock import patch

import pytest

from forge.orchestration import observation
from forge.shared.errors import MarketForgeError

HEALTH = dict(
    version=1,
    component="trades",
    pid=42,
    interval_ns=10**9,
    elapsed_ns=2 * 10**9,
    unix_ms=1000,
    running=True,
    connected=True,
    live=True,
    valid=True,
    ready=True,
    degraded=False,
    frames=3,
    rows=5,
    early_rows=0,
    lost_events=2,
)


def test_refresh_reports_age_without_claiming_liveness(tmp_path: Path) -> None:
    path = tmp_path / "health.json"
    path.write_text(json.dumps(HEALTH))
    with patch.object(observation, "time_ns", return_value=10**11):
        report = observation.read(path)
    assert report["kind"] == "health"
    assert report["recorded_running"] is report["recorded_ready"] is True
    assert report["sample_age_ms"] == 99000 and report["lost_events"] == 2
    assert not {"ready", "running", "live", "valid", "owned"} & report.keys()
    with patch.object(observation, "time_ns", return_value=0):
        assert observation.read(path)["sample_age_ms"] == -1000
    shutdown = tmp_path / "shutdown.json"
    retired = dict(
        HEALTH, running=False, connected=False, live=False, valid=False, ready=False, unix_ms=None
    )
    shutdown.write_text(json.dumps(retired))
    with pytest.raises(MarketForgeError):
        observation.read(shutdown)
    shutdown.replace(path)
    assert observation.read(path)["sample_age_ms"] is None
    assert observation.read(path)["recorded_ready"] is False
    shutdown.write_text(json.dumps(dict(retired, reporting_error=True)))
    summary = observation.read(shutdown)
    assert summary["kind"] == "shutdown" and summary["reporting_error"] is True


@pytest.mark.parametrize(
    "changes",
    [
        {"frames": 0, "rows": 0},
        {"frames": 0, "valid": False, "ready": False},
        {"version": True},
        {"version": 2},
        {"interval_ns": 999999},
        {"rows": 2**64},
        {"pid": 0},
        {"running": False},
        {"ready": "true"},
        {"connected": False},
        {"degraded": True},
        {"component": "private-value"},
        {"extra": "private-value"},
    ],
)
def test_bad_live_inputs_are_not_echoed(tmp_path: Path, changes: dict[str, object]) -> None:
    path = tmp_path / "health.json"
    path.write_text(json.dumps({**HEALTH, **changes}))
    with pytest.raises(MarketForgeError) as error:
        observation.read(path)
    assert "private-value" not in str(error.value)


def test_collector_requires_the_completion_marker(tmp_path: Path) -> None:
    path = tmp_path / "complete-v1"
    marker = dict(
        operation="record-fixture",
        source="loopback",
        accepted=5,
        committed=5,
        confirmed=True,
        writer="finished",
        depth_segments=2,
        native_coverage="unknown",
        durable=False,
    )
    path.write_text(json.dumps(marker))
    assert observation.read(path) == {"kind": "collector", **marker}
    for changes in (dict(committed=4), dict(confirmed=False), dict(durable=True)):
        path.write_text(json.dumps({**marker, **changes}))
        with pytest.raises(MarketForgeError):
            observation.read(path)


def test_redirected_bootstrap_is_flat_and_bounded(tmp_path: Path) -> None:
    path = tmp_path / "handover.json"
    bar = dict(
        first_ns=1,
        last_ns=4,
        available_ns=4,
        open=10000,
        high=10030,
        low=10000,
        close=10030,
        ticks=4,
        volume=4,
        buy_volume=2,
        sell_volume=2,
        delta=0,
        notional=40060,
    )
    document = dict(
        operation="bootstrap-fixture",
        source="loopback",
        activated=True,
        connected=False,
        generation=19,
        history=3,
        cut=13,
        recorder_first_id=7,
        recorder_epochs=1,
        catch_up_events=1,
        timing=dict(startup_ns=200, drain_ns=5),
        boundary=3,
        duplicates=2,
        buffer_events=3,
        buffer_bytes=168,
        applied=[11, 7, 100, 23, 60, 13, 71, 91],
        buy_count=4,
        high="100.7",
        bars=[
            bar,
            dict(
                bar,
                first_ns=5,
                last_ns=8,
                available_ns=8,
                open=10040,
                high=10070,
                low=10040,
                close=10070,
                notional=40220,
            ),
        ],
        price_scale=2,
        base_scale=3,
        depth_sequence=4,
        depth_fingerprint="sha256:" + "9" * 64,
    )
    body = json.dumps(document)
    path.write_text(body)
    result = observation.read(path)
    assert result["kind"] == "bootstrap" and result["drain_ns"] == 5
    assert result["applied_count"] == 8 and result["bar_count"] == 2
    assert all(type(v) in (str, int, bool) for v in result.values())
    for bad in (
        body.replace('"drain_ns": 5', '"drain_ns": 1, "drain_ns": 5'),
        body.replace('"ticks": 4', '"ticks": 3'),
        body.replace('"catch_up_events": 1', '"catch_up_events": 2'),
        body.replace('"drain_ns": 5', '"drain_ns": 201'),
        body.replace('"cut": 13', '"cut": 12'),
        body.replace('"price_scale": 2', '"price_scale": 3'),
        body.replace('"high": "100.7"', '"high": "100.700000000000000000000000001"'),
    ):
        path.write_text(bad)
        with pytest.raises(MarketForgeError):
            observation.read(path)


def test_descriptor_and_size_limits(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.chdir(tmp_path)
    root = Path("monitor")
    root.mkdir()
    path = root / "health.json"
    path.write_text(json.dumps(HEALTH).ljust(65536))
    assert observation.read(path)["kind"] == "health"
    parent = Path("alias")
    parent.symlink_to(root)
    link = Path("health.json")
    link.symlink_to(path)
    fifo = Path("pipe")
    os.mkfifo(fifo)
    for invalid in (root, parent / path.name, link, fifo, root / "missing"):
        with pytest.raises(MarketForgeError):
            observation.read(invalid)
    for bad in (path.read_bytes() + b" ", b"\xff", b"[" * 2000 + b"]" * 2000, b"{}{}"):
        path.write_bytes(bad)
        with pytest.raises(MarketForgeError):
            observation.read(path)
