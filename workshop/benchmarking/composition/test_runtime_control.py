"""Run one precompiled subject under all eight settings without measurements."""

import json
from pathlib import Path
from unittest.mock import patch
from uuid import uuid4

import pytest

from workshop.benchmarking.composition import runtime_control as control
from workshop.conformance import processes
from workshop.conformance.sources import file_digest


@pytest.fixture(scope="module")
def subject() -> tuple[Path, str]:
    result = processes.run(
        [
            "cargo",
            "build",
            "--frozen",
            "-j1",
            "-p",
            "marketforge-live",
            "--features",
            "live-trades",
            "--example",
            "runtime_control",
            "--message-format=json",
        ],
        timeout=240,
        check=True,
    )
    (binary,) = (
        Path(row["executable"])
        for row in map(json.loads, result.stdout.splitlines())
        if row.get("executable") and row["target"]["name"] == "runtime_control"
    )
    return binary, file_digest(binary)


def test_all_runtime_candidates(subject: tuple[Path, str]) -> None:
    binary, pin = subject
    candidates = control.candidates()
    assert len(candidates) == len(set(candidates)) == 8
    assert candidates[0] == control.Candidate(
        event_interval=61, max_io_events_per_tick=1024, nodelay=True
    )
    for candidate in candidates:
        attempt = uuid4()
        accepted = control.check(binary, candidate, executable_sha256=pin, attempt=attempt)
        assert accepted.attempt == attempt and accepted.executable_sha256 == pin
        assert accepted.candidate == candidate
        report = json.loads(accepted.report)
        assert report["applied"] == candidate.model_dump()
        assert report["trace"]["confirmed"] == [1, 0]
        assert [row[2] for row in report["trace"]["trades"]] == ["ETHUSDT"] * 2 + ["BTCUSDT"] * 2


def test_reject_unsupported_before_launch(subject: tuple[Path, str]) -> None:
    binary, pin = subject
    reference = control.candidates()[0]
    with patch.object(processes, "run") as launch:
        for key, value in (
            ("event_interval", True),
            ("event_interval", 0),
            ("max_io_events_per_tick", 1.0),
            ("max_io_events_per_tick", 1025),
            ("nodelay", 1),
            ("worker_threads", 2),
        ):
            invalid = reference.model_copy(update={key: value})
            with pytest.raises(ValueError):
                control.check(binary, invalid, executable_sha256=pin, attempt=uuid4())
        with pytest.raises(ValueError, match="Unrecognized"):
            control.check(binary, reference, executable_sha256="0" * 64, attempt=uuid4())
        launch.assert_not_called()


def test_executable_refusals(subject: tuple[Path, str]) -> None:
    binary, _ = subject
    for args, detail in (
        (["0", "1024", "true"], "event interval"),
        (["61", "0", "true"], "I/O event budget"),
        (["61", "1024", "1"], "TCP_NODELAY"),
        (["61", "1024", "true", "127.0.0.1:99"], "EVENT_INTERVAL"),
    ):
        result = processes.run([binary, *args], timeout=3)
        assert result.returncode != 0 and not result.stdout
        assert detail in result.stderr


def test_corrupt_or_swapped_receipt(subject: tuple[Path, str]) -> None:
    binary, pin = subject
    reference, other, *_ = control.candidates()
    report = control.check(binary, reference, executable_sha256=pin, attempt=uuid4()).report
    with pytest.raises(ValueError):
        control.verify(report, other)
    with pytest.raises(ValueError, match="Duplicate"):
        control.verify('{"workers": 1,' + report[1:], reference)
    for unexpected in (True, 1.0, 2):
        with pytest.raises(ValueError):
            control.verify(json.dumps(dict(json.loads(report), workers=unexpected)), reference)
    data = json.loads(report)
    data["trace"]["trades"][0][-1] += 1
    with pytest.raises(ValueError, match="financial trace"):
        control.verify(json.dumps(data), reference)
    with (
        pytest.raises(ValueError, match="changed"),
        patch.object(control, "file_digest", side_effect=[pin, "0" * 64]),
    ):
        control.check(binary, reference, executable_sha256=pin, attempt=uuid4())
