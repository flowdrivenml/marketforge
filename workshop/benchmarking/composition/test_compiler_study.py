"""Synthetic clocks and fixture files only. No timing trials."""

import json
from pathlib import Path
from unittest.mock import patch

import pytest

from workshop.benchmarking import matched
from workshop.benchmarking.composition import compiler_study as study
from workshop.conformance.evidence import canonical


def sample(mode: str, delay: int) -> bytes:
    control = mode in ("delay", "error")
    count = 32 if control else 4096
    interval = 320000 if control else 16000000
    checksum, expected = matched.reference(study.CASE)
    workload = matched.schedule(study.CASE, checksum, 1000)
    if control:
        workload, expected = matched.control_reference(study.CASE, False)
    rows: list[list[int]] = []
    last = 0
    for i in range(count):
        due = 1_000_000_000 + i // 16 * interval
        received = max(last, due)
        last = received + (10_000_000 if i == 0 and mode == "delay" else delay)
        rows.append([due, due, received, received, last])
    return canonical(
        dict(
            terminal="ok",
            mode=mode,
            invalidated=1,
            workload=workload,
            rows=rows,
            actual=expected,
            expected=expected,
            diagnostic="Error: Integrity(Decode)\n" if mode == "error" else "",
            refused=0,
            unfinished=0,
            admitted=count,
            offered=count,
            committed=count,
            clock_ns=1,
            observer_ns=1,
            warmup_ns=200000 if control else 250000000,
            peak=32,
            retained=12,
            allocations=1,
            cold_ns=1000,
            upgrade_ns=1000,
            subscription_ns=1000,
        )
    ).encode()


def test_reference_rows() -> None:
    assert study.check(sample("delay", 1), "delay") is None
    assert study.check(sample("error", 1), "error") is None
    raw = sample("sample", 100)
    assert study.check(raw, "sample-1") == 1600
    for key, value in (
        ("warmup_ns", 1),
        ("committed", 4095),
        ("invalidated", 0),
        ("actual", "3" * 64),
        ("workload", "1" * 64),
    ):
        with pytest.raises(ValueError):
            study.check(canonical({**json.loads(raw), key: value}).encode(), "sample-1")
    changed = json.loads(raw)
    changed["rows"][18][1] += 1
    with pytest.raises(ValueError, match="schedule"):
        study.check(canonical(changed).encode(), "sample-1")


def test_projection(tmp_path: Path) -> None:
    release, thin = (study.projection(tmp_path / p, p) for p in study.PROFILES)
    assert [p for p in release.files if release.files[p] != thin.files[p]] == ["Cargo.toml"]
    assert release.graph == thin.graph and release.identity != thin.identity
    assert "src/meter.rs" in release.files and "src/sink.rs" in release.files


def test_aborted_before_build(tmp_path: Path) -> None:
    with (
        patch.object(study.os, "sched_getaffinity", return_value={10}),
        patch.object(study, "context", side_effect=ValueError("drift")),
        pytest.raises(ValueError, match="drift"),
    ):
        study.measure(tmp_path / "study", host="synthetic", checkout="x")
    with pytest.raises(ValueError, match="interrupted"):
        study.audit(tmp_path / "study", host="synthetic", checkout="x", manifest_sha256="0" * 64)


def test_synthetic_pairs(tmp_path: Path) -> None:
    from workshop.builder.compile import Compiler, Profile, Recipe

    out = tmp_path / "study"

    def recipe(_folder: Path, profile: Profile) -> Recipe:
        return Recipe(
            compiler=Compiler(
                rustc="rust",
                cargo="cargo",
                target="target",
                environment="env",
                tools={},
                profile=profile,
            ),
            files={},
            graph=(),
        )

    def fake(binary: Path, case: str, rate: int, mode: str) -> object:
        assert rate == (1000 if mode == "sample" else 50000) and case == "bybit-prefix"
        return json.loads(sample(mode, 100 if binary.name == "release" else 90))

    fixture = tmp_path / "fixture"
    fixture.write_text("test-only")
    with (
        patch.object(study.os, "sched_getaffinity", return_value={10}),
        patch.object(study, "revision", return_value="x"),
        patch.object(study.run, "host_identity", return_value="fixture"),
        patch.object(study, "context", return_value={"order": study.ORDER}),
        patch.object(study, "projection", side_effect=recipe),
        patch.object(study.compile, "compile_release", return_value=fixture),
        patch.object(study.run, "trial", side_effect=fake) as trials,
    ):
        pin = study.measure(out, host="fixture", checkout="x")
        assert trials.call_count == 10
        assert [c.args[0].name for c in trials.call_args_list[4:]] == [
            "release",
            "thin-lto",
            "thin-lto",
            "release",
            "release",
            "thin-lto",
        ]
        assert study.audit(out, host="fixture", checkout="x", manifest_sha256=pin) == (
            ((1600, 1440),) * 3,
            "inconclusive",
        )
        (out / "release-sample-1.json").write_bytes((out / "thin-lto-sample-1.json").read_bytes())
        with pytest.raises(ValueError, match="identity"):
            study.audit(out, host="fixture", checkout="x", manifest_sha256=pin)


def test_synthetic_pgo_order(tmp_path: Path) -> None:
    from unittest.mock import Mock

    from workshop.builder import pgo
    from workshop.builder.plan import Plan
    from workshop.builder.test_pgo import replay
    from workshop.conformance.sources import file_digest
    from workshop.registry.catalog import digest

    trace = replay(31, 31000)
    paths = [tmp_path / p for p in ("release", "candidate", "profile")]
    for path in paths:
        path.write_text(path.name)
    release, candidate, profile = paths
    manifest = {
        "schema": "pgo-control-v1",
        "holdout": [trace.metadata()],
        "outputs": ["expected"],
        "candidate": {"executable": file_digest(candidate)},
        "use": {
            "inputs": {"subject": {"executable": file_digest(release)}},
            "profile": {"merged.profdata": file_digest(profile)},
        },
    }
    report = tmp_path / f"comparison-{digest(manifest)}.json"
    report.write_text(canonical(manifest))
    control = pgo.Comparison(profile, False, report, release, candidate)
    with (
        patch.object(pgo, "compare", return_value=control),
        patch.object(pgo, "replay", return_value=("expected", "15")) as launch,
        patch.object(study.platform, "node", return_value="test"),
        patch.object(study.os, "sched_getaffinity", return_value={1}),
        patch.object(study, "revision", return_value="fixture"),
    ):
        out = tmp_path / "results"
        pin = study.measure_pgo(
            Mock(spec=Plan),
            (replay(1, 1000),),
            (trace,),
            out,
            host="test",
            cpu=1,
            checkout="fixture",
            profdata=profile,
        )
        assert pin == file_digest(out / "manifest.json")
        assert [c.args[0] for c in launch.call_args_list] == [
            release,
            candidate,
            candidate,
            release,
            release,
            candidate,
        ]
        launch.return_value = ("wrong", "15")
        with pytest.raises(ValueError, match="Holdout behavior"):
            study.measure_pgo(
                Mock(spec=Plan),
                (replay(1, 1000),),
                (trace,),
                tmp_path / "failed",
                host="test",
                cpu=1,
                checkout="fixture",
                profdata=profile,
            )
        assert (tmp_path / "failed/attempt.failed").is_file()
