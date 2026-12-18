"""Retained synthetic rows and substitute processes only. No campaign or build."""

import json
import signal
import socket
import subprocess
import sys
from collections.abc import Sequence
from pathlib import Path
from unittest.mock import patch
from uuid import UUID, uuid4

import pytest

from forge.lab.optimization import live
from workshop.benchmarking import analytics, matched
from workshop.benchmarking.composition import compiler_study, optimization
from workshop.benchmarking.composition.test_compiler_study import sample
from workshop.benchmarking.test_matched import campaign as campaign
from workshop.benchmarking.test_matched import write
from workshop.builder.test_analytics_choice import plan_ids as plan_ids
from workshop.builder.test_analytics_choice import slow
from workshop.builder.test_analytics_choice import synthetic as synthetic
from workshop.conformance.sources import file_digest


@pytest.fixture
def study(monkeypatch: pytest.MonkeyPatch) -> live.Study:
    definition = live.Study(
        study_id=uuid4(),
        revision=1,
        protocol="e08-depth-v1",
        rate=1000,
        host="test",
        node="test-node",
        affinity=(10, 11),
        checkout="a" * 40,
    )
    monkeypatch.setattr(optimization.platform, "node", lambda: "test-node")
    monkeypatch.setattr(optimization.run, "host_identity", lambda: definition.host)
    monkeypatch.setattr(optimization, "revision", lambda: definition.checkout)

    def affinity(pid: int) -> set[int]:
        assert pid == 0
        return {10, 11}

    monkeypatch.setattr(optimization.os, "sched_getaffinity", affinity)
    return definition


def test_reduced_e08_inventory(synthetic: Path, study: live.Study) -> None:
    """The actual Builder selector accepts the reduced test matrix. Full admission cannot."""
    slow(synthetic, "bybit-direct", 1000)
    path = synthetic / "manifest.json"
    manifest = matched.Manifest.model_validate_json(path.read_bytes())
    path.write_text(manifest.model_copy(update={"revision": study.checkout}).model_dump_json())
    archive = optimization.Archive(synthetic.parent)
    pin = live.Campaign(attempt=UUID(synthetic.name), manifest=file_digest(path))
    with patch.object(analytics, "revision", return_value=study.checkout):
        with pytest.raises(ValueError, match="repeated timing trials"):
            archive.audit(study, pin)
        with pytest.raises(ValueError, match="Invalid artifact"):
            archive.audit(study, pin.model_copy(update={"manifest": "0" * 64}))
        (synthetic / "supervisor.failed").touch()
        with pytest.raises(ValueError, match="interrupted"):
            archive.audit(study, pin)


def test_compiler_adapter(tmp_path: Path, study: live.Study) -> None:
    definition = study.model_copy(update={"protocol": "compiler-pairs-v1"})
    root = tmp_path / str(uuid4())
    root.mkdir()
    pins = {"release": "1" * 64, "thin-lto": "2" * 64}
    for i, (profile, mode) in enumerate(compiler_study.ORDER):
        if not mode.startswith("sample-"):
            continue
        name = f"{profile}-{mode}.json"
        data = json.loads(sample("sample", 100 if profile == "release" else 80))
        data["rows"] = [[n + i * 10**10 for n in row] for row in data["rows"]]
        pins[name] = write(root, name, {"observation": data})
    pin = write(
        root,
        "manifest.json",
        {
            "plan": "a" * 64,
            "recipes": {p: {"profile": p} for p in compiler_study.PROFILES},
            "pins": pins,
        },
    )
    campaign_pin = live.Campaign(attempt=UUID(root.name), manifest=pin)
    archive = optimization.Archive(tmp_path)
    with patch.object(
        compiler_study, "audit", return_value=(((1600, 1280),) * 3, "lower")
    ) as checked:
        result = archive.audit(definition, campaign_pin)
        checked.assert_called_once_with(
            root, host=study.host, checkout=study.checkout, manifest_sha256=pin
        )
        assert result.candidate == "thin-lto" and result.objectives_ns == (1600, 1280)
        assert result.builds[0].executable == pins["release"]
        checked.return_value = (((4_999_999, 1000),) * 3, "lower")
        assert archive.audit(definition, campaign_pin).candidate == "thin-lto"
        checked.return_value = (((5_000_000, 1000), (1600, 1280), (1600, 1280)), "lower")
        limited = archive.audit(definition, campaign_pin)
        assert limited.candidate is None and limited.service_passed == (False, True)
        (root / "release-sample-2.json").write_text("{}")
        with pytest.raises(ValueError, match="Invalid artifact"):
            archive.audit(definition, campaign_pin)


@pytest.mark.parametrize(
    ("exc", "reason"),
    [(KeyboardInterrupt(), "cancelled"), (subprocess.TimeoutExpired("synthetic", 1), "timeout")],
)
def test_failure_retention(
    tmp_path: Path, study: live.Study, exc: BaseException, reason: str
) -> None:
    attempt = uuid4()
    archive = optimization.Archive(tmp_path)

    def launch() -> live.Comparison:
        return optimization.execute_depth(
            archive, study, attempt=attempt, authorized_study=study.digest, timeout_seconds=60
        )

    with patch.object(optimization.processes, "run", side_effect=exc) as runner:
        with pytest.raises(type(exc)):
            launch()
        assert runner.call_count == 1 and runner.call_args.kwargs["env"]["CARGO_BUILD_JOBS"] == "1"
        with pytest.raises(FileExistsError):
            launch()
        assert runner.call_count == 1
    marker = tmp_path / str(attempt) / "supervisor.failed"
    assert json.loads(marker.read_text()) == {
        "phase": "build",
        "reason": reason,
        "request": file_digest(marker.parent / "request.json"),
    }


def test_admission_and_preflight_failure(tmp_path: Path, study: live.Study) -> None:
    archive = optimization.Archive(tmp_path)
    attempt = uuid4()

    def launch(pin: str) -> live.Comparison:
        return optimization.execute_depth(
            archive, study, attempt=attempt, authorized_study=pin, timeout_seconds=60
        )

    def substitute(
        command: Sequence[str | Path], **kwargs: object
    ) -> subprocess.CompletedProcess[str]:
        assert 0 < float(str(kwargs["timeout"])) <= 60
        return subprocess.CompletedProcess(
            command, int(command[-1] == "check"), "output", "diagnostic"
        )

    with patch.object(optimization.processes, "run", side_effect=substitute) as runner:
        with pytest.raises(ValueError, match="approved"):
            launch("wrong")
        with (
            patch.object(optimization.os, "sched_getaffinity", return_value={10}),
            pytest.raises(ValueError, match="unavailable"),
        ):
            launch(study.digest)
        runner.assert_not_called()
        assert not list(tmp_path.iterdir())
        with pytest.raises(subprocess.CalledProcessError):
            launch(study.digest)
        assert runner.call_count == 2
        path = tmp_path / str(attempt)
        assert json.loads((path / "supervisor.failed").read_text())["phase"] == "check"
        assert (path / "check.log").read_text() == "outputdiagnostic"
        assert not (path / "complete").exists()


def test_attempt_pin_and_reopen(tmp_path: Path, study: live.Study) -> None:
    attempt = uuid4()
    archive = optimization.Archive(tmp_path)
    path = tmp_path / str(attempt)
    pin = live.Campaign(attempt=attempt, manifest=write(tmp_path, "fixture", {}))
    result = live.Comparison(
        study=study,
        campaign=pin,
        builds=(
            live.Build(plan="0" * 64, recipe="1" * 64, executable="2" * 64),
            live.Build(plan="3" * 64, recipe="4" * 64, executable="5" * 64),
        ),
        observations=tuple(f"{i:064x}" for i in range(96)),
        workload="6" * 64,
        completion_p99_ns=((100, 100), (100, 100), (100, 100)),
        signal="inconclusive",
        service_passed=(True, True),
    )

    def substitute(
        command: Sequence[str | Path], **kwargs: object
    ) -> subprocess.CompletedProcess[str]:
        if command[-1] == "measure":
            write(path, "manifest.json", {})
            with pytest.raises(ValueError, match="pin"):
                archive.audit(study, pin)
        return subprocess.CompletedProcess(command, 0, "", "")

    def reviewed(root: Path, definition: live.Study, pinned: live.Campaign) -> live.Comparison:
        assert root == path and definition == study
        return result.model_copy(update={"campaign": pinned})

    with (
        patch.object(optimization.processes, "run", side_effect=substitute) as runner,
        patch.object(optimization, "_depth", side_effect=reviewed),
    ):
        measured = optimization.execute_depth(
            archive, study, attempt=attempt, authorized_study=study.digest, timeout_seconds=60
        )
        assert measured.campaign.receipt == file_digest(path / "complete")
        assert measured.campaign.manifest == pin.manifest
        assert [c.args[0][-1] for c in runner.call_args_list] == ["build", "check", "measure"]
        assert archive.audit(study, measured.campaign).campaign == measured.campaign
        with pytest.raises(ValueError, match="different study"):
            archive.audit(study.model_copy(update={"rate": 10000}), measured.campaign)
        for target in ("request.json", "complete"):
            saved = (path / target).read_bytes()
            (path / target).write_bytes(saved + b" ")
            with pytest.raises(ValueError):
                archive.audit(study, measured.campaign)
            (path / target).write_bytes(saved)
        with (
            patch.object(optimization.platform, "node", return_value="other"),
            pytest.raises(ValueError, match="drift"),
        ):
            archive.audit(study, measured.campaign)
        with (
            patch.object(optimization.os, "sched_getaffinity", return_value={10, 11, 12}),
            pytest.raises(ValueError, match="drift"),
        ):
            archive.audit(study, measured.campaign)
        with (
            patch.object(optimization.Path, "cwd", return_value=tmp_path),
            pytest.raises(ValueError, match="drift"),
        ):
            archive.audit(study, measured.campaign)
        (path / "request.json").unlink()
        (path / "complete").unlink()
        with pytest.raises(FileNotFoundError):
            archive.audit(study, measured.campaign)
        assert runner.call_count == 3


@pytest.mark.parametrize("event", ["outer", "nested", "occupied", "cancel"])
def test_owned_tool_tree(event: str, tmp_path: Path) -> None:
    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind("")
        listener.listen()
        listener.settimeout(3)
        tool = (
            "import os,signal,socket\n"
            "signal.alarm(10)\n"
            "if os.fork()==0:\n"
            "    signal.alarm(10)\n"
            "    s=socket.socket(socket.AF_UNIX)\n"
            f"    s.connect({listener.getsockname()!r})\n"
            "signal.pause()\n"
        )
        marker = tmp_path / "nested.failed"
        if event == "occupied":
            marker.write_bytes(b"preserve")
        inner = 1 if event in {"nested", "occupied"} else 8
        driver = (
            "import sys\n"
            "from pathlib import Path\n"
            "from workshop.conformance import processes\n"
            f"processes.own_session(timeout_marker=Path({str(marker)!r}))\n"
            f"processes.run([sys.executable,'-c',{tool!r}],timeout={inner})"
        )
        command = [sys.executable, "-c", driver]
        if event in {"nested", "occupied"}:
            result = optimization.processes.run(command, timeout=5)
            assert result.returncode == -signal.SIGKILL
            assert optimization.processes.nested_timeout(marker) == (event == "nested")
            if event == "occupied":
                assert marker.read_bytes() == b"preserve"
            else:
                marker.write_bytes(marker.read_bytes() + b"x")
                assert not optimization.processes.nested_timeout(marker)
        elif event == "outer":
            with pytest.raises(subprocess.TimeoutExpired):
                optimization.processes.run(command, timeout=1)
            assert not marker.exists()
        else:

            def cancel(*args: object, **kwargs: object) -> None:
                with listener.accept()[0] as peer:
                    peers.append(peer.dup())
                raise KeyboardInterrupt

            peers: list[socket.socket] = []
            with (
                patch.object(subprocess.Popen, "communicate", side_effect=cancel),
                pytest.raises(KeyboardInterrupt),
            ):
                optimization.processes.run(command, timeout=5)
            with peers[0] as child:
                child.settimeout(2)
                assert child.recv(1) == b""
            return
        with listener.accept()[0] as child:
            child.settimeout(2)
            assert child.recv(1) == b""


@pytest.mark.parametrize("code", [-signal.SIGKILL, -signal.SIGTERM, 17])
def test_unmarked_phase_failure(tmp_path: Path, study: live.Study, code: int) -> None:
    attempt = uuid4()
    directory = tmp_path / str(attempt)
    child = subprocess.CompletedProcess(["fixture"], code, "diagnostic", "")
    with (
        patch.object(optimization.processes, "run", return_value=child),
        pytest.raises(subprocess.CalledProcessError),
    ):
        optimization.execute_depth(
            optimization.Archive(tmp_path),
            study,
            attempt=attempt,
            authorized_study=study.digest,
            timeout_seconds=10,
        )
    failure = json.loads((directory / "supervisor.failed").read_bytes())
    assert failure["reason"] == ("unexpected-termination" if code < 0 else "phase-exit")
    assert failure["returncode"] == code
    assert failure.get("signal") == (-code if code < 0 else None)
    assert not (directory / "complete").exists()


def test_owned_deadline_reason(tmp_path: Path, study: live.Study) -> None:
    attempt = uuid4()
    directory = tmp_path / str(attempt)
    run_child = optimization.processes.run

    def substitute(
        command: Sequence[str | Path], **kwargs: object
    ) -> subprocess.CompletedProcess[str]:
        # Run the actual phase entry point and private session with a disposable
        # substitute for the build. No toolchain or campaign invocation.
        script = """
import runpy, sys
from unittest.mock import patch
from workshop.benchmarking.composition import build, run
from workshop.conformance import processes
def nested(directory):
    processes.run([sys.executable, "-c", "import time; time.sleep(8)"], timeout=0.2)
with (patch.object(build,"build",nested), patch.object(run,"host_identity",return_value="test"),
      patch("platform.node",return_value="test-node"), patch("os.sched_getaffinity",return_value={10,11}),
      patch("workshop.benchmarking.verify_cents.revision",return_value="a"*40)):
    runpy.run_module("workshop.benchmarking.composition.optimization", run_name="__main__")
"""
        return run_child([sys.executable, "-c", script, *command[-3:]], timeout=5)

    with (
        patch.object(optimization.processes, "run", side_effect=substitute),
        pytest.raises(subprocess.CalledProcessError),
    ):
        optimization.execute_depth(
            optimization.Archive(tmp_path),
            study,
            attempt=attempt,
            authorized_study=study.digest,
            timeout_seconds=10,
        )
    failure = json.loads((directory / "supervisor.failed").read_bytes())
    assert failure["phase"] == "build" and failure["reason"] == "timeout", (
        directory / "build.log"
    ).read_text()
    assert failure["returncode"] == -signal.SIGKILL and failure["signal"] == signal.SIGKILL
    (marker,) = directory.glob("*.timeout.failed")
    assert failure["request"] == file_digest(directory / "request.json")
    assert failure["request"] in marker.name
    assert 0 < marker.stat().st_size <= 64
    with pytest.raises(ValueError, match="interrupted"):
        optimization.run.eligible(directory)
    assert not (directory / "complete").exists()
